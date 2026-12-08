import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type ReactNode,
} from "react";
import {
  contrast,
  css,
  ensureContrast,
  hexToHsl,
  hslToHex,
  mix,
  normalizeHex,
  readableOn,
  shift,
  type HSL,
} from "../theme/color";

export type Mode = "claro" | "escuro";

export interface Look {
  /** cor principal da aplicação — define marca, ações e foco */
  accent: string;
  /** tom do fundo: mais suave ou mais denso, sem mexer na cor */
  surface: number; // 0..100 (0 = suave, 50 = padrão, 100 = denso)
  /** cantos mais arredondados ou mais retos */
  radius: number; // 0..100
  /** separadores e contornos mais visíveis */
  borders: number; // 0..100
  /** texto um pouco maior */
  textScale: number; // 90..115
  /** animações de transição */
  motion: boolean;
}

export interface CategoryColor {
  color: string;
  icon: string;
}

export interface AppearanceState {
  mode: Mode;
  followSystem: boolean;
  look: Look;
  categoryColors: Record<string, CategoryColor>;
}

export interface AppearanceApi extends AppearanceState {
  setMode: (m: Mode) => void;
  toggleMode: () => void;
  setFollowSystem: (v: boolean) => void;
  setLook: (patch: Partial<Look>) => void;
  setCategoryColor: (id: string, color: string) => void;
  setCategoryIcon: (id: string, icon: string) => void;
  resetCategory: (id: string) => void;
  resetAll: () => void;
  defaultCategoryColor: (id: string) => string;
  modeIsAuto: boolean;
}

export const DEFAULT_LOOK: Look = {
  accent: "",
  surface: 50,
  radius: 50,
  borders: 50,
  textScale: 100,
  motion: true,
};

/** Cores iniciais por área de assunto — o usuário troca o que quiser. */
export const DEFAULT_CATEGORY_COLORS: Record<string, CategoryColor> = {
  jogos: { color: "#1e90e3", icon: "gamepad" },
  fotos: { color: "#4aaef4", icon: "image" },
  trabalho: { color: "#0d72be", icon: "briefcase" },
  videos: { color: "#86cbfb", icon: "film" },
  desenvolvimento: { color: "#0a5795", icon: "code" },
  documentos: { color: "#3f9fd8", icon: "file-text" },
  instaladores: { color: "#2b9af0", icon: "download" },
  musica: { color: "#6fb6ea", icon: "music" },
  backups: { color: "#5b7793", icon: "archive" },
  "sem-categoria": { color: "#8ba4bc", icon: "folder" },
};

const DEFAULT_MODE_ACCENT: Record<Mode, string> = {
  claro: "#1479c9",
  escuro: "#e8b93f",
};

const STORAGE_KEY = "diskmind.appearance.v1";
const LEGACY_THEME_KEY = "diskmind.theme";

interface Stored extends Partial<AppearanceState> {
  accentByMode?: Partial<Record<Mode, string>>;
}

function load(): { state: AppearanceState; accentByMode: Record<Mode, string> } {
  const accentByMode = { ...DEFAULT_MODE_ACCENT };
  let state: AppearanceState = {
    mode: "escuro",
    followSystem: false,
    look: { ...DEFAULT_LOOK },
    categoryColors: { ...DEFAULT_CATEGORY_COLORS },
  };

  const legacy = localStorage.getItem(LEGACY_THEME_KEY);
  if (legacy === "claro" || legacy === "escuro") state.mode = legacy;

  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (raw) {
      const saved = JSON.parse(raw) as Stored;
      if (saved.mode === "claro" || saved.mode === "escuro") state.mode = saved.mode;
      if (typeof saved.followSystem === "boolean") state.followSystem = saved.followSystem;
      if (saved.look) state.look = { ...DEFAULT_LOOK, ...saved.look };
      if (saved.categoryColors) {
        state.categoryColors = { ...DEFAULT_CATEGORY_COLORS, ...saved.categoryColors };
      }
      if (saved.accentByMode) {
        if (saved.accentByMode.claro) accentByMode.claro = saved.accentByMode.claro;
        if (saved.accentByMode.escuro) accentByMode.escuro = saved.accentByMode.escuro;
      }
    }
  } catch {
    // preferência corrompida: segue com os padrões
  }

  return { state, accentByMode };
}

/**
 * Constrói a paleta completa a partir da cor e dos ajustes do usuário.
 *
 * As regras que garantem que "qualquer cor funciona":
 * - fundos, textos e linhas saem do mesmo matiz da cor principal;
 * - a cor da ação é ajustada só na luminosidade até ficar legível;
 * - o texto em cima dela escolhe sozinho branco ou escuro.
 */
export function buildPalette(mode: Mode, look: Look) {
  const accent = normalizeHex(look.accent || DEFAULT_MODE_ACCENT[mode]);
  const a = hexToHsl(accent);
  const isDark = mode === "escuro";
  const t = look.surface / 100; // 0 suave → 1 denso

  const bgL = isDark ? 3.5 + t * 4.5 : 98.2 - t * 5.4;
  const bg = hslToHex({ h: a.h, s: Math.min(a.s, isDark ? 14 : 26), l: bgL });
  const deep = hslToHex({ h: a.h, s: Math.min(a.s, isDark ? 16 : 30), l: bgL + (isDark ? -1.5 : -2.2) });

  const surface = hslToHex({ h: a.h, s: isDark ? 8 : 40, l: bgL + (isDark ? 4 : 3.6) });
  const surface2 = hslToHex({ h: a.h, s: isDark ? 8 : 44, l: bgL + (isDark ? 6.5 : 5.4) });
  const surface3 = hslToHex({ h: a.h, s: isDark ? 9 : 46, l: bgL + (isDark ? 9.5 : 7.6) });

  // texto: matiz da cor principal, escuro no claro e creme no escuro
  const text = hslToHex({
    h: a.h,
    s: isDark ? 9 : 32,
    l: isDark ? 95 - t * 3 : 9 + t * 4,
  });
  const textSoft = isDark
    ? hslToHex({ h: a.h, s: 8, l: 86 - t * 4 })
    : hslToHex({ h: a.h, s: 26, l: 20 + t * 4 });
  const textMuted = isDark
    ? hslToHex({ h: a.h, s: 8, l: 66 - t * 4 })
    : hslToHex({ h: a.h, s: 20, l: 44 + t * 4 });
  const textFaint = isDark
    ? hslToHex({ h: a.h, s: 8, l: 48 - t * 3 })
    : hslToHex({ h: a.h, s: 16, l: 62 + t * 3 });

  const b = 0.25 + (look.borders / 100) * 1.5;
  const border = isDark
    ? hslToHex({ h: a.h, s: 10, l: bgL + 13 * b })
    : hslToHex({ h: a.h, s: 28, l: bgL - 9 * b });
  const borderStrong = isDark
    ? hslToHex({ h: a.h, s: 11, l: bgL + 19 * b })
    : hslToHex({ h: a.h, s: 30, l: bgL - 15 * b });
  const divider = isDark
    ? hslToHex({ h: a.h, s: 10, l: bgL + 9 * b })
    : hslToHex({ h: a.h, s: 26, l: bgL - 5.5 * b });

  // ação sempre legível; no claro ela aprofunda, no escuro ela ilumina
  const primaryRaw = isDark
    ? a.l < 55
      ? hslToHex({ ...a, l: a.l + 18, s: Math.min(100, a.s + 8) })
      : accent
    : a.l > 55
      ? hslToHex({ ...a, l: a.l - 16, s: Math.min(100, a.s + 6) })
      : accent;
  const primary = ensureContrast(primaryRaw, isDark ? surface : surface, 4.6);
  const onPrimary = readableOn(primary);

  const hover = isDark ? shift(primary, 6) : shift(primary, -6);
  const active = isDark ? shift(primary, -7) : shift(primary, -12);

  const softL = isDark ? 15 : 95.5;
  const primarySoft = hslToHex({ h: a.h, s: isDark ? 34 : 78, l: softL });
  const primaryBorder = hslToHex({ h: a.h, s: isDark ? 40 : 62, l: isDark ? 30 : 82 });

  const hoverBg = isDark ? mix(surface, primary, 0.1) : mix(surface2, primary, 0.1);
  const activeBg = isDark ? mix(surface, primary, 0.17) : mix(surface2, primary, 0.18);
  const selectBg = isDark ? mix(surface, primary, 0.24) : mix(surface2, primary, 0.24);

  const ok = isDark ? "#52c99a" : ensureContrast("#12805c", surface, 4.6);
  const warn = isDark ? "#f0c04b" : ensureContrast("#9a6206", surface, 4.6);
  const danger = isDark ? "#f0837a" : ensureContrast("#c33a3a", surface, 4.6);

  const radius = 4 + (look.radius / 100) * 12; // 4..16
  const radiusSm = Math.max(3, radius * 0.62);
  const radiusLg = radius * 1.5;

  const vars: Record<string, string> = {
    "--bg": bg,
    "--bg-deep": deep,
    "--surface": surface,
    "--surface-2": surface2,
    "--surface-3": surface3,
    "--surface-raised": surface,

    "--text": text,
    "--text-soft": textSoft,
    "--text-muted": textMuted,
    "--text-faint": textFaint,
    "--text-on-primary": onPrimary,

    "--border": border,
    "--border-strong": borderStrong,
    "--divider": divider,

    "--brand-50": hslToHex({ h: a.h, s: isDark ? 26 : 90, l: isDark ? 9 : 98 }),
    "--brand-100": hslToHex({ h: a.h, s: isDark ? 30 : 86, l: isDark ? 13 : 95 }),
    "--brand-200": hslToHex({ h: a.h, s: isDark ? 34 : 82, l: isDark ? 18 : 90 }),
    "--brand-300": hslToHex({ h: a.h, s: 60, l: isDark ? 26 : 80 }),
    "--brand-400": hslToHex({ h: a.h, s: isDark ? 58 : 72, l: isDark ? 40 : 66 }),
    "--brand-500": hslToHex({ h: a.h, s: 72, l: 52 }),
    "--brand-600": hslToHex({ h: a.h, s: 74, l: 44 }),
    "--brand-700": hslToHex({ h: a.h, s: 76, l: 36 }),
    "--brand-800": hslToHex({ h: a.h, s: 78, l: 28 }),
    "--brand-900": hslToHex({ h: a.h, s: 80, l: 20 }),

    "--primary": primary,
    "--primary-hover": hover,
    "--primary-active": active,
    "--primary-soft": primarySoft,
    "--primary-soft-hover": hslToHex({ h: a.h, s: isDark ? 36 : 74, l: softL + (isDark ? 3 : -2.5) }),
    "--primary-border": primaryBorder,
    "--on-primary": onPrimary,

    "--brand-gradient": `linear-gradient(135deg, ${hslToHex({ h: a.h, s: 78, l: isDark ? 62 : 66 })} 0%, ${primary} 55%, ${hslToHex({ h: a.h, s: 80, l: isDark ? 32 : 34 })} 100%)`,
    "--brand-gradient-soft": `linear-gradient(135deg, ${surface2} 0%, ${mix(surface2, primary, 0.08)} 55%, ${mix(surface3, primary, 0.14)} 100%)`,
    "--rail-gradient": `linear-gradient(180deg, ${surface2} 0%, ${surface} 100%)`,

    "--ok": ok,
    "--ok-soft": isDark ? mix(surface, ok, 0.14) : mix(surface, ok, 0.09),
    "--ok-border": isDark ? mix(surface, ok, 0.34) : mix(surface, ok, 0.24),
    "--warn": warn,
    "--warn-soft": isDark ? mix(surface, warn, 0.13) : mix(surface, warn, 0.1),
    "--warn-border": isDark ? mix(surface, warn, 0.32) : mix(surface, warn, 0.26),
    "--danger": danger,
    "--danger-soft": isDark ? mix(surface, danger, 0.13) : mix(surface, danger, 0.09),
    "--danger-border": isDark ? mix(surface, danger, 0.32) : mix(surface, danger, 0.24),
    "--info": primary,
    "--info-soft": primarySoft,

    "--focus": primary,
    "--focus-ring": `0 0 0 3px ${css({ ...a, l: isDark ? 45 : 55 }, 0.4)}`,

    "--rail-bg": `linear-gradient(180deg, ${surface2} 0%, ${surface} 100%)`,
    "--card-bg": surface,
    "--hover-bg": hoverBg,
    "--active-bg": activeBg,
    "--select-bg": selectBg,
    "--table-head-bg": surface2,
    "--table-row-hover": hoverBg,
    "--scroll-thumb": borderStrong,
    "--gauge-track": isDark ? hslToHex({ h: a.h, s: 10, l: bgL + 11 }) : hslToHex({ h: a.h, s: 26, l: bgL - 8 }),
    "--overlay": isDark ? "rgba(0,0,0,0.62)" : css({ ...a, l: 20 }, 0.34),

    "--r-xs": `${Math.max(3, radiusSm - 1)}px`,
    "--r-sm": `${radiusSm}px`,
    "--r-md": `${radius * 0.82}px`,
    "--r-lg": `${radius}px`,
    "--r-xl": `${radiusLg}px`,
    "--r-pill": "999px",

    "--shadow-xs": isDark ? "0 1px 1px rgba(0,0,0,0.45)" : `0 1px 1px ${css({ ...a, l: 20 }, 0.06)}`,
    "--shadow-sm": isDark
      ? "0 1px 3px rgba(0,0,0,0.5)"
      : `0 1px 2px ${css({ ...a, l: 20 }, 0.08)}, 0 1px 1px ${css({ ...a, l: 20 }, 0.04)}`,
    "--shadow-md": isDark
      ? "0 6px 18px rgba(0,0,0,0.55)"
      : `0 4px 14px ${css({ ...a, l: 20 }, 0.1)}, 0 1px 3px ${css({ ...a, l: 20 }, 0.06)}`,
    "--shadow-lg": isDark ? "0 22px 50px rgba(0,0,0,0.7)" : `0 18px 44px ${css({ ...a, l: 20 }, 0.18)}`,
    "--shadow-rail": `1px 0 0 ${border}`,

    "--font-size-base": `${13.5 * (look.textScale / 100)}px`,
    "--dur-fast": look.motion ? "110ms" : "0ms",
    "--dur": look.motion ? "180ms" : "0ms",
    "--dur-slow": look.motion ? "320ms" : "0ms",
  };

  return { vars, accent, mode: isDark ? "dark" : "light" } as const;
}

const Ctx = createContext<AppearanceApi | null>(null);

export function AppearanceProvider({ children }: { children: ReactNode }) {
  const initial = useRef(load());
  const [mode, setModeState] = useState<Mode>(initial.current.state.mode);
  const [followSystem, setFollowSystemState] = useState(initial.current.state.followSystem);
  const [look, setLookState] = useState<Look>(initial.current.state.look);
  const [categoryColors, setCategoryColors] = useState<Record<string, CategoryColor>>(
    initial.current.state.categoryColors,
  );
  const [accentByMode, setAccentByMode] = useState<Record<Mode, string>>(initial.current.accentByMode);
  const [systemDark, setSystemDark] = useState<boolean>(() =>
    typeof window !== "undefined" && window.matchMedia
      ? window.matchMedia("(prefers-color-scheme: dark)").matches
      : true,
  );

  // segue o sistema quando o usuário pede
  useEffect(() => {
    if (!window.matchMedia) return;
    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener?.("change", onChange);
    return () => mq.removeEventListener?.("change", onChange);
  }, []);

  const effectiveMode: Mode = followSystem ? (systemDark ? "escuro" : "claro") : mode;
  const currentAccent = look.accent || accentByMode[mode];

  // aplica a paleta completa em variáveis CSS
  useEffect(() => {
    const { vars, mode: scheme } = buildPalette(effectiveMode, { ...look, accent: currentAccent });
    const root = document.documentElement;
    root.dataset.theme = effectiveMode;
    root.style.colorScheme = scheme;
    Object.entries(vars).forEach(([k, v]) => root.style.setProperty(k, v));
  }, [effectiveMode, look, currentAccent]);

  // persiste
  useEffect(() => {
    const payload: Stored = {
      mode,
      followSystem,
      look,
      categoryColors,
      accentByMode,
    };
    localStorage.setItem(STORAGE_KEY, JSON.stringify(payload));
    localStorage.setItem(LEGACY_THEME_KEY, mode);
  }, [mode, followSystem, look, categoryColors, accentByMode]);

  const setMode = useCallback(
    (m: Mode) => {
      // guarda a cor do modo que está saindo, para voltar com ela depois
      setAccentByMode((prev) => ({ ...prev, [effectiveMode]: currentAccent }));
      setModeState(m);
      setLookState((prev) => ({ ...prev, accent: "" }));
    },
    [currentAccent, effectiveMode],
  );

  const toggleMode = useCallback(() => {
    setMode(effectiveMode === "claro" ? "escuro" : "claro");
  }, [effectiveMode, setMode]);

  const setFollowSystem = useCallback((v: boolean) => {
    setFollowSystemState(v);
  }, []);

  const setLook = useCallback((patch: Partial<Look>) => {
    setLookState((prev) => {
      const next = { ...prev, ...patch };
      if (patch.accent !== undefined) {
        setAccentByMode((prevAccents) => ({
          ...prevAccents,
          [effectiveMode]: normalizeHex(patch.accent!),
        }));
        next.accent = normalizeHex(patch.accent!);
      }
      return next;
    });
  }, [effectiveMode]);

  const setCategoryColor = useCallback((id: string, color: string) => {
    setCategoryColors((prev) => ({
      ...prev,
      [id]: { ...(prev[id] ?? DEFAULT_CATEGORY_COLORS[id] ?? { icon: "folder" }), color: normalizeHex(color) },
    }));
  }, []);

  const setCategoryIcon = useCallback((id: string, icon: string) => {
    setCategoryColors((prev) => ({
      ...prev,
      [id]: {
        ...(prev[id] ?? { color: DEFAULT_CATEGORY_COLORS[id]?.color ?? "#1e90e3" }),
        icon,
      },
    }));
  }, []);

  const resetCategory = useCallback((id: string) => {
    setCategoryColors((prev) => {
      const next = { ...prev };
      if (DEFAULT_CATEGORY_COLORS[id]) next[id] = DEFAULT_CATEGORY_COLORS[id];
      else delete next[id];
      return next;
    });
  }, []);

  const resetAll = useCallback(() => {
    setLookState({ ...DEFAULT_LOOK });
    setCategoryColors({ ...DEFAULT_CATEGORY_COLORS });
    setAccentByMode({ ...DEFAULT_MODE_ACCENT });
    setFollowSystemState(false);
  }, []);

  const defaultCategoryColor = useCallback(
    (id: string) => DEFAULT_CATEGORY_COLORS[id]?.color ?? "#8ba4bc",
    [],
  );

  const value = useMemo<AppearanceApi>(
    () => ({
      mode: effectiveMode,
      followSystem,
      look: { ...look, accent: currentAccent },
      categoryColors,
      setMode,
      toggleMode,
      setFollowSystem,
      setLook,
      setCategoryColor,
      setCategoryIcon,
      resetCategory,
      resetAll,
      defaultCategoryColor,
      modeIsAuto: followSystem,
    }),
    [
      effectiveMode,
      followSystem,
      look,
      currentAccent,
      categoryColors,
      setMode,
      toggleMode,
      setFollowSystem,
      setLook,
      setCategoryColor,
      setCategoryIcon,
      resetCategory,
      resetAll,
      defaultCategoryColor,
    ],
  );

  return <Ctx.Provider value={value}>{children}</Ctx.Provider>;
}

export function useAppearance(): AppearanceApi {
  const ctx = useContext(Ctx);
  if (!ctx) throw new Error("useAppearance precisa do AppearanceProvider");
  return ctx;
}

/** Cor da categoria já resolvida (respeita a escolha do usuário). */
export function useCategoryColor() {
  const { categoryColors, defaultCategoryColor } = useAppearance();
  return (id: string) => categoryColors[id]?.color ?? defaultCategoryColor(id);
}

/** Sugestões de cor para o seletor — funcionam nas duas versões. */
export const ACCENT_SUGGESTIONS: { name: string; color: string }[] = [
  { name: "Azul-céu", color: "#1e90e3" },
  { name: "Dourado", color: "#e8b93f" },
  { name: "Turquesa", color: "#17a2a2" },
  { name: "Verde", color: "#3f9e58" },
  { name: "Violeta", color: "#8a6ad8" },
  { name: "Rosa", color: "#d9578a" },
  { name: "Terracota", color: "#cc7048" },
  { name: "Grafite", color: "#6b7280" },
];

export const CATEGORY_PALETTE = [
  "#1e90e3", "#4aaef4", "#0d72be", "#17a2a2", "#3f9e58",
  "#7a9e3f", "#e8b93f", "#d98c2e", "#cc7048", "#d9578a",
  "#8a6ad8", "#5b7793", "#8ba4bc", "#2b2b33",
];

/** Ícones disponíveis para categorias. */
export const CATEGORY_ICONS = [
  "folder", "file-text", "image", "film", "music", "code", "gamepad",
  "briefcase", "download", "archive", "camera", "book", "layers",
  "cpu", "cloud", "star", "zap", "users", "heart", "box",
];

export function describeContrast(color: string, bg: string): { value: number; label: string } {
  const value = contrast(color, bg);
  const label = value >= 7 ? "Ótimo" : value >= 4.5 ? "Bom" : value >= 3 ? "Aceitável" : "Difícil de ler";
  return { value, label };
}

export { hslToHex, hexToHsl };
export type { HSL };
