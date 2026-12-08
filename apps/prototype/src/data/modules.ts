import type { IconName } from "../components/Icons";

/** Módulos que o usuário pode ligar e desligar na navegação. */
export type ModuleId =
  | "visao"
  | "espacos"
  | "arquivos"
  | "assuntos"
  | "limpeza"
  | "organizar"
  | "permissao"
  | "aparencia"
  | "ajuda"
  | "config";

export interface ModuleDef {
  id: ModuleId;
  label: string;
  icon: IconName;
  summary: string;
  available: boolean;
  /** módulo que não pode ser desligado */
  fixed?: boolean;
}

export const MODULES: ModuleDef[] = [
  {
    id: "visao",
    label: "Visão geral",
    icon: "gauge",
    summary: "Um retrato do que está ocupando espaço agora.",
    available: true,
  },
  {
    id: "espacos",
    label: "Meus espaços",
    icon: "drive",
    summary: "Seus discos, pendrives e a nuvem, com o quanto ainda cabe.",
    available: true,
  },
  {
    id: "arquivos",
    label: "Arquivos",
    icon: "folder-tree",
    summary: "Navegue pelas pastas e veja o conteúdo antes de decidir.",
    available: true,
  },
  {
    id: "assuntos",
    label: "Assuntos",
    icon: "tags",
    summary: "Agrupe arquivos por assunto: Jogos, Fotos, Trabalho…",
    available: true,
  },
  {
    id: "limpeza",
    label: "Limpeza",
    icon: "trash",
    summary: "Sugestões do que pode sair, sempre com o motivo.",
    available: true,
  },
  {
    id: "organizar",
    label: "Organizar",
    icon: "plan",
    summary: "Mover e apagar com prévia, confirmação e opção de desfazer.",
    available: true,
  },
  {
    id: "permissao",
    label: "Permissão de administrador",
    icon: "shield",
    summary: "Quando o Guilume precisa de mais acesso e por quê.",
    available: true,
  },
  {
    id: "aparencia",
    label: "Aparência",
    icon: "palette",
    summary: "Cores da aplicação, texto e cores dos assuntos.",
    available: true,
  },
  {
    id: "ajuda",
    label: "Como usar",
    icon: "help",
    summary: "Passo a passo de cada coisa que você pode fazer.",
    available: true,
    fixed: true,
  },
  {
    id: "config",
    label: "Configurações",
    icon: "settings",
    summary: "Busca, avisos, assistente e seus dados.",
    available: true,
    fixed: true,
  },
];

export const DEFAULT_MODULES: Record<ModuleId, boolean> = MODULES.reduce(
  (acc, m) => ({ ...acc, [m.id]: true }),
  {} as Record<ModuleId, boolean>,
);

export function moduleById(id: ModuleId): ModuleDef {
  return MODULES.find((m) => m.id === id)!;
}

/** Identificadores de ícones dos assuntos, com nome amigável. */
export const ICON_LABELS: Record<string, string> = {
  folder: "Pasta",
  "file-text": "Documento",
  image: "Foto",
  film: "Vídeo",
  music: "Música",
  code: "Código",
  gamepad: "Jogo",
  briefcase: "Trabalho",
  download: "Download",
  archive: "Arquivo compactado",
  camera: "Câmera",
  book: "Estudo",
  layers: "Camadas",
  cpu: "Sistema",
  cloud: "Nuvem",
  star: "Favoritos",
  zap: "Rápido",
  users: "Pessoas",
  heart: "Pessoal",
  box: "Caixa",
};
