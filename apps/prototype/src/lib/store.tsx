import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
  type ReactNode,
} from "react";
import { files, plans as seedPlans, type FileEntry, type Plan } from "../data/mock";
import { DEFAULT_MODULES, moduleById, type ModuleId } from "../data/modules";
import { acharNaArvore, carregarRetrato, type NoDaArvore, type Origem } from "./retrato";

export type RouteId = ModuleId;

export interface Toast {
  id: number;
  tone: "ok" | "warn" | "danger" | "info";
  title: string;
  body?: string;
}

interface Store {
  route: RouteId;
  go: (r: RouteId) => void;

  visibleModules: Record<ModuleId, boolean>;
  setModuleVisible: (id: ModuleId, visible: boolean) => void;
  showAllModules: () => void;
  hideOptionalModules: () => void;

  preview: FileEntry | null;
  openPreview: (f: FileEntry) => void;
  closePreview: () => void;

  selected: Set<string>;
  toggleSelected: (id: string) => void;
  selectMany: (ids: string[], on?: boolean) => void;
  clearSelected: () => void;

  collection: FileEntry[];
  setCollection: (f: FileEntry[]) => void;

  plans: Plan[];
  addPlan: (p: Omit<Plan, "id" | "createdAt">) => string;
  updatePlan: (id: string, patch: Partial<Plan>) => void;

  toasts: Toast[];
  toast: (t: Omit<Toast, "id">) => void;
  dismissToast: (id: number) => void;

  deferred: Set<string>;
  deferFile: (id: string) => void;

  /** assunto aberto na tela de Assuntos */
  activeCategory: string;
  setActiveCategory: (id: string) => void;

  /** "Como usar": tópico aberto */
  guideTopic: string | null;
  setGuideTopic: (id: string | null) => void;

  /**
   * De onde vêm os números da tela: do disco de verdade (`real`) ou do exemplo
   * (`exemplo`). A tela **precisa** mostrar isso — número de exemplo sem aviso
   * faz a pessoa achar que o Guilume leu o computador dela.
   */
  origem: Origem | null;
  recarregarRetrato: () => void;
  carregando: boolean;

  /**
   * A pasta aberta na tela de arquivos, quando se navega o disco de verdade.
   * `null` significa "não estou navegando"; a tela então usa o exemplo.
   */
  pastaAberta: NoDaArvore | null;
  abrirPasta: (caminho: string) => void;
  subirPasta: () => void;
}

const Ctx = createContext<Store | null>(null);
const NAV_KEY = "guilume.modules.v1";

function loadModules(): Record<ModuleId, boolean> {
  try {
    const raw = localStorage.getItem(NAV_KEY);
    if (raw) return { ...DEFAULT_MODULES, ...(JSON.parse(raw) as Record<ModuleId, boolean>) };
  } catch {
    /* preferência inválida: segue o padrão */
  }
  return { ...DEFAULT_MODULES };
}

export function StoreProvider({ children }: { children: ReactNode }) {
  const [route, setRoute] = useState<RouteId>("visao");
  const [visibleModules, setVisibleModules] =
    useState<Record<ModuleId, boolean>>(loadModules);
  const [preview, setPreview] = useState<FileEntry | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [collection, setCollection] = useState<FileEntry[]>(files);
  const [plans, setPlans] = useState<Plan[]>(seedPlans);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [deferred, setDeferred] = useState<Set<string>>(new Set());
  const [activeCategory, setActiveCategory] = useState("jogos");
  const [guideTopic, setGuideTopic] = useState<string | null>(null);
  const [origem, setOrigem] = useState<Origem | null>(null);
  const [carregando, setCarregando] = useState(true);
  const [pastaAberta, setPastaAberta] = useState<NoDaArvore | null>(null);
  const [tentativa, setTentativa] = useState(0);

  useEffect(() => {
    localStorage.setItem(NAV_KEY, JSON.stringify(visibleModules));
  }, [visibleModules]);

  // Uma vez ao abrir: tenta o retrato do disco de verdade. Se não houver
  // arquivo, a tela segue com o exemplo e avisa — nunca quebra.
  useEffect(() => {
    const controle = new AbortController();
    let vivo = true;
    setCarregando(true);

    carregarRetrato("C", controle.signal)
      .then((resultado) => {
        if (!vivo) return;
        setOrigem(resultado);
        // Começa na raiz do disco: é o panorama que a pessoa espera ver.
        setPastaAberta(resultado.tipo === "real" ? resultado.retrato.arvore : null);
      })
      .catch(() => {
        /* abortado: outra tentativa assumiu */
      })
      .finally(() => {
        if (vivo) setCarregando(false);
      });

    return () => {
      vivo = false;
      controle.abort();
    };
  }, [tentativa]);

  const recarregarRetrato = useCallback(() => setTentativa((n) => n + 1), []);

  const abrirPasta = useCallback(
    (caminho: string) => {
      if (origem?.tipo !== "real") return;
      const achado = acharNaArvore(origem.retrato.arvore, caminho);
      // Caminho que a árvore não conhece (leitura antiga): ignora em vez de
      // abrir uma tela vazia e deixar a pessoa sem saber o que houve.
      if (achado) setPastaAberta(achado);
    },
    [origem],
  );

  const subirPasta = useCallback(() => {
    if (origem?.tipo !== "real" || !pastaAberta) return;
    const raiz = origem.retrato.arvore;
    if (pastaAberta.caminho.toLowerCase() === raiz.caminho.toLowerCase()) return;

    const posicao = pastaAberta.caminho.replace(/\+$/, "").lastIndexOf("\\");
    const acima = posicao === -1 ? raiz.caminho : pastaAberta.caminho.slice(0, posicao);
    const achado = acharNaArvore(raiz, acima);
    setPastaAberta(achado ?? raiz);
  }, [origem, pastaAberta]);

  const go = useCallback((r: RouteId) => {
    setRoute(r);
    document.querySelector(".view")?.scrollTo({ top: 0 });
  }, []);

  const setModuleVisible = useCallback((id: ModuleId, visible: boolean) => {
    if (moduleById(id).fixed) return;
    setVisibleModules((prev) => ({ ...prev, [id]: visible }));
  }, []);

  const showAllModules = useCallback(() => setVisibleModules({ ...DEFAULT_MODULES }), []);

  const hideOptionalModules = useCallback(() => {
    setVisibleModules((prev) => {
      const next = { ...prev };
      (Object.keys(next) as ModuleId[]).forEach((k) => {
        next[k] = moduleById(k).fixed ?? false;
      });
      next.arquivos = true;
      return next;
    });
  }, []);

  const openPreview = useCallback((f: FileEntry) => setPreview(f), []);
  const closePreview = useCallback(() => setPreview(null), []);

  const toggleSelected = useCallback((id: string) => {
    setSelected((prev) => {
      const next = new Set(prev);
      next.has(id) ? next.delete(id) : next.add(id);
      return next;
    });
  }, []);

  const selectMany = useCallback((ids: string[], on = true) => {
    setSelected((prev) => {
      const next = new Set(prev);
      ids.forEach((id) => (on ? next.add(id) : next.delete(id)));
      return next;
    });
  }, []);

  const clearSelected = useCallback(() => setSelected(new Set()), []);

  const addPlan = useCallback((p: Omit<Plan, "id" | "createdAt">) => {
    const id = `plan-${String(Math.floor(Math.random() * 900) + 100)}`;
    setPlans((prev) => [{ ...p, id, createdAt: new Date().toISOString() } as Plan, ...prev]);
    return id;
  }, []);

  const updatePlan = useCallback((id: string, patch: Partial<Plan>) => {
    setPlans((prev) => prev.map((p) => (p.id === id ? { ...p, ...patch } : p)));
  }, []);

  const dismissToast = useCallback((id: number) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const toast = useCallback((t: Omit<Toast, "id">) => {
    const id = Date.now() + Math.random();
    setToasts((prev) => [...prev.slice(-2), { ...t, id }]);
    window.setTimeout(() => setToasts((prev) => prev.filter((x) => x.id !== id)), 5200);
  }, []);

  const deferFile = useCallback((id: string) => {
    setDeferred((prev) => new Set(prev).add(id));
  }, []);

  const value = useMemo<Store>(
    () => ({
      route,
      go,
      visibleModules,
      setModuleVisible,
      showAllModules,
      hideOptionalModules,
      preview,
      openPreview,
      closePreview,
      selected,
      toggleSelected,
      selectMany,
      clearSelected,
      collection,
      setCollection,
      plans,
      addPlan,
      updatePlan,
      toasts,
      toast,
      dismissToast,
      deferred,
      deferFile,
      activeCategory,
      setActiveCategory,
      guideTopic,
      setGuideTopic,
      origem,
      recarregarRetrato,
      carregando,
      pastaAberta,
      abrirPasta,
      subirPasta,
    }),
    [
      route,
      go,
      visibleModules,
      setModuleVisible,
      showAllModules,
      hideOptionalModules,
      preview,
      openPreview,
      closePreview,
      selected,
      toggleSelected,
      selectMany,
      clearSelected,
      collection,
      plans,
      addPlan,
      updatePlan,
      toasts,
      toast,
      dismissToast,
      deferred,
      deferFile,
      activeCategory,
      guideTopic,
      origem,
      recarregarRetrato,
      carregando,
      pastaAberta,
      abrirPasta,
      subirPasta,
    ],
  );

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useStore(): Store {
  const ctx = useContext(Ctx);
  if (!ctx) throw new Error("useStore precisa do StoreProvider");
  return ctx;
}
