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

export type Theme = "claro" | "escuro";
export type RouteId =
  | "painel"
  | "volumes"
  | "explorador"
  | "categorias"
  | "descartaveis"
  | "planos"
  | "permissoes"
  | "config"
  | "design";

export interface Toast {
  id: number;
  tone: "ok" | "warn" | "danger" | "info";
  title: string;
  body?: string;
}

interface Store {
  theme: Theme;
  setTheme: (t: Theme) => void;
  toggleTheme: () => void;

  route: RouteId;
  go: (r: RouteId) => void;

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
}

const Ctx = createContext<Store | null>(null);

function initialTheme(): Theme {
  const saved = localStorage.getItem("diskmind.theme");
  if (saved === "claro" || saved === "escuro") return saved;
  return "escuro";
}

export function StoreProvider({ children }: { children: ReactNode }) {
  const [theme, setThemeState] = useState<Theme>(initialTheme);
  const [route, setRoute] = useState<RouteId>("painel");
  const [preview, setPreview] = useState<FileEntry | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [collection, setCollection] = useState<FileEntry[]>(files);
  const [plans, setPlans] = useState<Plan[]>(seedPlans);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [deferred, setDeferred] = useState<Set<string>>(new Set());

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("diskmind.theme", theme);
  }, [theme]);

  const setTheme = useCallback((t: Theme) => setThemeState(t), []);
  const toggleTheme = useCallback(
    () => setThemeState((t) => (t === "claro" ? "escuro" : "claro")),
    [],
  );

  const go = useCallback((r: RouteId) => {
    setRoute(r);
    document.querySelector(".view")?.scrollTo({ top: 0 });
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
    setPlans((prev) => [
      { ...p, id, createdAt: new Date().toISOString() } as Plan,
      ...prev,
    ]);
    return id;
  }, []);

  const updatePlan = useCallback((id: string, patch: Partial<Plan>) => {
    setPlans((prev) => prev.map((p) => (p.id === id ? { ...p, ...patch } : p)));
  }, []);

  const dismissToast = useCallback((id: number) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const toast = useCallback(
    (t: Omit<Toast, "id">) => {
      const id = Date.now() + Math.random();
      setToasts((prev) => [...prev.slice(-2), { ...t, id }]);
      window.setTimeout(() => setToasts((prev) => prev.filter((x) => x.id !== id)), 5200);
    },
    [],
  );

  const deferFile = useCallback((id: string) => {
    setDeferred((prev) => new Set(prev).add(id));
  }, []);

  const value = useMemo<Store>(
    () => ({
      theme,
      setTheme,
      toggleTheme,
      route,
      go,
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
    }),
    [
      theme,
      setTheme,
      toggleTheme,
      route,
      go,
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
    ],
  );

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useStore(): Store {
  const ctx = useContext(Ctx);
  if (!ctx) throw new Error("useStore precisa do StoreProvider");
  return ctx;
}
