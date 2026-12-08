import type { FileKind } from "../data/mock";

const UNITS = ["B", "KB", "MB", "GB", "TB"];

/** 1.284.000.000 -> "1,28 GB" (pt-BR, vírgula decimal) */
export function formatBytes(bytes: number, decimals = 2): string {
  if (!bytes) return "0 B";
  const i = Math.min(UNITS.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const v = bytes / Math.pow(1024, i);
  const d = i <= 1 ? 0 : decimals;
  return `${v.toLocaleString("pt-BR", {
    minimumFractionDigits: d,
    maximumFractionDigits: d,
  })} ${UNITS[i]}`;
}

/** separa número e unidade para compor KPIs */
export function splitBytes(bytes: number): { value: string; unit: string } {
  if (!bytes) return { value: "0", unit: "B" };
  const i = Math.min(UNITS.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const v = bytes / Math.pow(1024, i);
  const d = i <= 1 ? 0 : v < 10 ? 2 : 1;
  return {
    value: v.toLocaleString("pt-BR", { minimumFractionDigits: d, maximumFractionDigits: d }),
    unit: UNITS[i],
  };
}

export function formatNumber(n: number): string {
  return n.toLocaleString("pt-BR");
}

export function formatDate(iso: string | null, withTime = true): string {
  if (!iso) return "nunca";
  const d = new Date(iso);
  const date = d.toLocaleDateString("pt-BR", { day: "2-digit", month: "short", year: "numeric" });
  if (!withTime) return date;
  const time = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
  return `${date} · ${time}`;
}

export function formatDateShort(iso: string | null): string {
  if (!iso) return "—";
  return new Date(iso).toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit", year: "2-digit" });
}

export function daysAgo(iso: string | null): string {
  if (!iso) return "sem registro";
  const diff = Date.now() - new Date(iso).getTime();
  const days = Math.round(diff / 86_400_000);
  if (days <= 0) return "hoje";
  if (days === 1) return "ontem";
  if (days < 30) return `há ${days} dias`;
  if (days < 365) return `há ${Math.round(days / 30)} meses`;
  const years = Math.floor(days / 365);
  return `há ${years} ${years === 1 ? "ano" : "anos"}`;
}

export const kindMeta: Record<FileKind, { label: string; tone: string; bg: string; fg: string }> = {
  imagem: { label: "Imagem", tone: "#4aaef4", bg: "rgba(74,174,244,0.14)", fg: "#1e90e3" },
  pdf: { label: "PDF", tone: "#e2685a", bg: "rgba(226,104,90,0.13)", fg: "#c65142" },
  documento: { label: "Documento", tone: "#3f7fd8", bg: "rgba(63,127,216,0.13)", fg: "#3468b0" },
  planilha: { label: "Planilha", tone: "#2f9e78", bg: "rgba(47,158,120,0.13)", fg: "#25805f" },
  video: { label: "Vídeo", tone: "#9a6fd8", bg: "rgba(154,111,216,0.14)", fg: "#7f55be" },
  audio: { label: "Áudio", tone: "#c99a2e", bg: "rgba(201,154,46,0.14)", fg: "#a67d18" },
  arquivo: { label: "Arquivo", tone: "#8496a8", bg: "rgba(132,150,168,0.14)", fg: "#6b7d8f" },
  codigo: { label: "Código", tone: "#5a8fa8", bg: "rgba(90,143,168,0.14)", fg: "#47768c" },
  instalador: { label: "Instalador", tone: "#7a8794", bg: "rgba(122,135,148,0.14)", fg: "#63707c" },
};

export function extOf(name: string): string {
  const i = name.lastIndexOf(".");
  return i > 0 ? name.slice(i + 1).toLowerCase() : "";
}

/** treemap simples: agrupa em colunas para ocupar o card */
export function treemapColumns<T>(items: T[], columns = 4): T[][] {
  const cols: T[][] = Array.from({ length: columns }, () => []);
  items.forEach((item, i) => cols[i % columns].push(item));
  return cols;
}
