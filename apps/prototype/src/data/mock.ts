export type FileKind =
  | "imagem"
  | "pdf"
  | "documento"
  | "planilha"
  | "video"
  | "audio"
  | "arquivo"
  | "codigo"
  | "instalador";

export type Accuracy = "verificado" | "estimado";

export interface FileEntry {
  id: string;
  name: string;
  path: string;
  volume: string;
  kind: FileKind;
  size: number; // bytes
  modified: string; // ISO
  lastUse: string | null; // ISO — estimativa composta
  accuracy: Accuracy;
  category: string;
  ownerApp: string | null;
  openNow: boolean;
  duplicateOf?: string;
  disposable: boolean;
  disposableScore?: number; // 0..100
  reasons?: string[];
  tags?: string[];
  protectedPath?: boolean;
  thumb?: string;
  /** metadados específicos do formato, usados na prévia */
  meta?: Record<string, string>;
  /** texto amostral para prévia de PDF/documento */
  excerpt?: string[];
}

export const volumes = [
  {
    id: "C:",
    label: "Windows (C:)",
    fs: "NTFS",
    kind: "SSD NVMe",
    total: 512_110_190_592,
    free: 118_324_428_800,
    guid: "3f9c2d1a-9f42-4a53-b3d1-6f2e4c0b8a11",
    scannedAt: "2026-12-08T14:02:00-03:00",
    incremental: true,
    protectedRoot: true,
  },
  {
    id: "B:",
    label: "Backup (B:)",
    fs: "NTFS",
    kind: "HD externo USB 3.0",
    total: 2_000_398_934_016,
    free: 1_202_249_588_736,
    guid: "8a1e77c4-2b98-4fe1-9a1e-1c0d5e7f3a02",
    scannedAt: "2026-12-07T22:31:00-03:00",
    incremental: false,
    protectedRoot: true,
  },
  {
    id: "E:",
    label: "PENDRIVE (E:)",
    fs: "exFAT",
    kind: "Pendrive",
    total: 61_506_912_256,
    free: 43_318_444_032,
    guid: "c5d0a9b8-7712-4c8a-9f11-22bb44cc55dd",
    scannedAt: null,
    incremental: false,
    protectedRoot: true,
  },
  {
    id: "OD",
    label: "OneDrive",
    fs: "Nuvem",
    kind: "Somente nuvem",
    total: 1_099_511_627_776,
    free: 604_817_653_760,
    guid: "—",
    scannedAt: null,
    incremental: false,
    protectedRoot: true,
  },
];

export const categories = [
  { id: "jogos", name: "Jogos", size: 188_420_000_000, count: 21_402, color: "#1e90e3", files: 8 },
  { id: "fotos", name: "Fotos", size: 96_310_000_000, count: 42_890, color: "#4aaef4", files: 12 },
  { id: "trabalho", name: "Trabalho", size: 74_120_000_000, count: 12_311, color: "#0d72be", files: 14 },
  { id: "videos", name: "Vídeos", size: 61_870_000_000, count: 981, color: "#86cbfb", files: 5 },
  { id: "desenvolvimento", name: "Desenvolvimento", size: 44_200_000_000, count: 88_412, color: "#0a5795", files: 9 },
  { id: "documentos", name: "Documentos", size: 12_940_000_000, count: 6_120, color: "#b9e0fe", files: 11 },
  { id: "instaladores", name: "Instaladores", size: 9_610_000_000, count: 74, color: "#2b9af0", files: 4 },
  { id: "musica", name: "Música", size: 7_980_000_000, count: 2_881, color: "#dcefff", files: 3 },
  { id: "backups", name: "Backups", size: 6_420_000_000, count: 312, color: "#5b7793", files: 3 },
  { id: "sem-categoria", name: "Sem categoria", size: 2_140_000_000, count: 1_209, color: "#8ba4bc", files: 4 },
];

export const files: FileEntry[] = [
  {
    id: "f-001",
    name: "Contrato de Locação — Assinado.pdf",
    path: "C:\\Users\\andre\\Documentos\\Contratos\\Contrato de Locação — Assinado.pdf",
    volume: "C:",
    kind: "pdf",
    size: 2_847_129,
    modified: "2026-03-14T10:22:00-03:00",
    lastUse: "2026-11-28T09:41:00-03:00",
    accuracy: "verificado",
    category: "trabalho",
    ownerApp: "Adobe Acrobat Reader",
    openNow: true,
    disposable: false,
    tags: ["contrato", "imóvel", "2026"],
    thumb: "doc",
    meta: {
      Páginas: "12",
      Página: "1 de 12",
      Autor: "Imobiliária Paulista Ltda.",
      Criado: "14/03/2026 10:04",
      "Assinaturas": "3 assinaturas digitais",
      "Tamanho da página": "A4 · 595 × 842 pt",
    },
    excerpt: [
      "CONTRATO DE LOCAÇÃO RESIDENCIAL",
      "LOCADOR: Imobiliária Paulista Ltda., CNPJ 12.345.678/0001-90.",
      "LOCATÁRIO: André Nunes, CPF 000.000.000-00.",
      "CLÁUSULA 1ª — O objeto desta locação é o imóvel situado na Rua das Acácias, 214, apto. 73.",
      "CLÁUSULA 2ª — O prazo da locação é de 30 (trinta) meses, com início em 01/04/2026.",
      "CLÁUSULA 3ª — O aluguel mensal é de R$ 2.400,00, com vencimento no dia 5 de cada mês.",
      "CLÁUSULA 4ª — O reajuste anual seguirá o IGP-M acumulado dos últimos 12 meses.",
    ],
  },
  {
    id: "f-002",
    name: "Captura de tela 2026-11-30 184512.png",
    path: "C:\\Users\\andre\\Imagens\\Capturas\\Captura de tela 2026-11-30 184512.png",
    volume: "C:",
    kind: "imagem",
    size: 1_204_811,
    modified: "2026-11-30T18:45:12-03:00",
    lastUse: "2026-11-30T18:45:12-03:00",
    accuracy: "estimado",
    category: "sem-categoria",
    ownerApp: null,
    openNow: false,
    duplicateOf: "f-003",
    disposable: true,
    disposableScore: 92,
    reasons: [
      "É uma cópia exata de outro arquivo: mesmo conteúdo, byte por byte",
      "Captura de tela sem edição há 8 dias",
      "Mesma pasta tem 412 capturas dos últimos 30 dias",
    ],
    tags: ["captura", "duplicata"],
    thumb: "shot",
    meta: {
      Resolução: "2560 × 1440",
      Formato: "PNG · RGBA",
      "Criado por": "Ferramenta de Captura do Windows",
      Pasta: "Imagens\\Capturas",
    },
    excerpt: [],
  },
  {
    id: "f-003",
    name: "Captura de tela 2026-11-30 184512 (1).png",
    path: "C:\\Users\\andre\\Imagens\\Capturas\\Captura de tela 2026-11-30 184512 (1).png",
    volume: "C:",
    kind: "imagem",
    size: 1_204_811,
    modified: "2026-11-30T18:45:12-03:00",
    lastUse: "2026-11-30T18:45:12-03:00",
    accuracy: "estimado",
    category: "sem-categoria",
    ownerApp: null,
    openNow: false,
    duplicateOf: "f-002",
    disposable: true,
    disposableScore: 92,
    reasons: [
      "É cópia exata de “Captura de tela 2026-11-30 184512.png”",
      "Mesmo tamanho e mesmo conteúdo do arquivo original",
    ],
    tags: ["captura", "duplicata"],
    thumb: "shot",
    meta: {
      Resolução: "2560 × 1440",
      Formato: "PNG · RGBA",
      "Conteúdo idêntico a": "Captura de tela 2026-11-30 184512.png",
    },
  },
  {
    id: "f-004",
    name: "Praia do Forte — pôr do sol.jpg",
    path: "C:\\Users\\andre\\Imagens\\Viagens\\2026\\Praia do Forte — pôr do sol.jpg",
    volume: "C:",
    kind: "imagem",
    size: 6_882_004,
    modified: "2026-01-18T17:52:00-03:00",
    lastUse: "2026-12-02T20:12:00-03:00",
    accuracy: "verificado",
    category: "fotos",
    ownerApp: "Fotos",
    openNow: false,
    disposable: false,
    tags: ["viagem", "Bahia", "favorito"],
    thumb: "photo-1",
    meta: {
      Resolução: "6000 × 4000",
      Câmera: "Canon EOS R6 · RF 24-70mm",
      Abertura: "f/8 · 1/250 s · ISO 100",
      Local: "Praia do Forte, BA",
      Formato: "JPEG · sRGB",
    },
  },
  {
    id: "f-005",
    name: "Relatório trimestral — Q3 2026.xlsx",
    path: "B:\\Trabalho\\2026\\Q3\\Relatório trimestral — Q3 2026.xlsx",
    volume: "B:",
    kind: "planilha",
    size: 8_140_800,
    modified: "2026-10-02T11:30:00-03:00",
    lastUse: "2026-11-14T15:03:00-03:00",
    accuracy: "verificado",
    category: "trabalho",
    ownerApp: "Microsoft Excel",
    openNow: false,
    disposable: false,
    tags: ["financeiro", "Q3"],
    thumb: "sheet",
    meta: {
      Planilhas: "7",
      Linhas: "18.402",
      Autor: "André Nunes",
      "Última alteração": "02/10/2026 11:30",
    },
    excerpt: ["Resumo", "Receita | Custo | Margem", "1.284.000 | 812.400 | 36,7%"],
  },
  {
    id: "f-006",
    name: "Instalador_Setup_Antigo_v2.4.1.exe",
    path: "B:\\Instaladores\\Instalador_Setup_Antigo_v2.4.1.exe",
    volume: "B:",
    kind: "instalador",
    size: 3_290_155_008,
    modified: "2024-06-11T08:00:00-03:00",
    lastUse: null,
    accuracy: "estimado",
    category: "instaladores",
    ownerApp: null,
    openNow: false,
    disposable: true,
    disposableScore: 78,
    reasons: [
      "Instalador de programa que já está instalado em versão mais nova",
      "Nenhum uso registrado em 900 dias",
      "Assinatura digital expirou em 2024",
    ],
    tags: ["instalador", "obsoleto"],
    thumb: "exe",
    meta: {
      Versão: "2.4.1",
      "Assinatura": "Vencida em agosto de 2024",
      "Versão instalada": "5.2.0 (mais nova)",
    },
  },
  {
    id: "f-007",
    name: "steamapps — Cyberpunk 2077",
    path: "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Cyberpunk 2077",
    volume: "C:",
    kind: "arquivo",
    size: 78_402_000_000,
    modified: "2026-08-04T19:20:00-03:00",
    lastUse: "2026-10-19T22:48:00-03:00",
    accuracy: "verificado",
    category: "jogos",
    ownerApp: "Steam",
    openNow: false,
    disposable: false,
    protectedPath: true,
    tags: ["jogo", "Steam"],
    thumb: "game",
    meta: {
      Plataforma: "Steam",
      "Pasta do jogo": "steamapps\\common\\Cyberpunk 2077",
      "Tempo de jogo": "142 h",
      "É protegida?": "Sim, é uma pasta de programas",
    },
  },
  {
    id: "f-008",
    name: "Aula 04 — Modelagem de dados.mp4",
    path: "B:\\Cursos\\Banco de Dados\\Aula 04 — Modelagem de dados.mp4",
    volume: "B:",
    kind: "video",
    size: 1_998_115_200,
    modified: "2026-05-22T21:10:00-03:00",
    lastUse: "2026-09-08T19:00:00-03:00",
    accuracy: "estimado",
    category: "videos",
    ownerApp: "VLC media player",
    openNow: false,
    disposable: false,
    tags: ["curso", "faculdade"],
    thumb: "video",
    meta: {
      Duração: "1 h 12 min",
      Resolução: "1920 × 1080 · 30 fps",
      "Formato do vídeo": "H.264 / AAC",
      Bitrate: "3,6 Mbps",
    },
  },
  {
    id: "f-009",
    name: "backup-antigo-2023.zip",
    path: "B:\\Backups\\backup-antigo-2023.zip",
    volume: "B:",
    kind: "arquivo",
    size: 4_117_233_664,
    modified: "2023-11-01T03:00:00-03:00",
    lastUse: null,
    accuracy: "estimado",
    category: "backups",
    ownerApp: null,
    openNow: false,
    disposable: true,
    disposableScore: 64,
    reasons: [
      "Arquivo compactado sem acesso há 1.130 dias",
      "Há um backup mais recente de 2026 na mesma pasta",
      "72% do conteúdo já existe descompactado no volume C:",
    ],
    tags: ["backup", "antigo"],
    thumb: "zip",
    meta: {
      Formato: "ZIP · deflate",
      Arquivos: "14.208",
      "Backup mais recente": "Backups\\completo-2026-11.zip",
    },
  },
  {
    id: "f-010",
    name: "main.rs",
    path: "C:\\Users\\andre\\Projetos\\diskmind\\crates\\dm-daemon\\src\\main.rs",
    volume: "C:",
    kind: "codigo",
    size: 42_118,
    modified: "2026-12-08T12:44:00-03:00",
    lastUse: "2026-12-08T12:44:00-03:00",
    accuracy: "verificado",
    category: "desenvolvimento",
    ownerApp: "Code",
    openNow: true,
    disposable: false,
    tags: ["diskmind", "rust"],
    thumb: "code",
    meta: {
      Linguagem: "Rust",
      Linhas: "1.284",
      "Versão guardada": "sim, sem mudanças pendentes",
    },
    excerpt: [
      "fn main() -> anyhow::Result<()> {",
      "    let pipe = dm_api::pipe::accept()?;",
      "    dm_api::serve(pipe, dm_daemon::services())?;",
      "    Ok(())",
      "}",
    ],
  },
  {
    id: "f-011",
    name: "Foto da família — Natal 2025.jpg",
    path: "C:\\Users\\andre\\Imagens\\Família\\Foto da família — Natal 2025.jpg",
    volume: "C:",
    kind: "imagem",
    size: 4_112_890,
    modified: "2025-12-25T22:14:00-03:00",
    lastUse: "2026-12-01T21:30:00-03:00",
    accuracy: "verificado",
    category: "fotos",
    ownerApp: "Fotos",
    openNow: false,
    disposable: false,
    tags: ["família", "favorito"],
    thumb: "photo-2",
    meta: {
      Resolução: "4032 × 3024",
      Câmera: "iPhone 15 Pro",
      Local: "São Paulo, SP",
      "Pessoas": "4 detectadas",
    },
  },
  {
    id: "f-012",
    name: "Nota fiscal — Mercado (outubro).pdf",
    path: "C:\\Users\\andre\\Downloads\\Nota fiscal — Mercado (outubro).pdf",
    volume: "C:",
    kind: "pdf",
    size: 184_320,
    modified: "2026-10-31T20:11:00-03:00",
    lastUse: "2026-10-31T20:11:00-03:00",
    accuracy: "estimado",
    category: "documentos",
    ownerApp: null,
    openNow: false,
    disposable: true,
    disposableScore: 58,
    reasons: [
      "Baixado em Downloads e nunca mais aberto",
      "Nota fiscal de compra já lançada na planilha de gastos",
    ],
    tags: ["nota", "downloads"],
    thumb: "doc",
    meta: {
      Páginas: "1",
      Emissor: "Supermercado Bom Preço",
      Valor: "R$ 486,72",
      "Chave de acesso": "3526 1012 3456 7800 0190 5500 1000 0486 7218",
    },
    excerpt: [
      "DANFE — DOCUMENTO AUXILIAR DA NOTA FISCAL ELETRÔNICA",
      "Supermercado Bom Preço Ltda. — CNPJ 12.345.678/0001-90",
      "Data de emissão: 31/10/2026",
      "Valor total: R$ 486,72",
      "Itens: 34",
    ],
  },
  {
    id: "f-013",
    name: "Podcast — Ep. 118 (cópia).mp3",
    path: "C:\\Users\\andre\\Downloads\\Podcast — Ep. 118 (cópia).mp3",
    volume: "C:",
    kind: "audio",
    size: 74_412_032,
    modified: "2026-06-02T07:20:00-03:00",
    lastUse: "2026-06-02T07:20:00-03:00",
    accuracy: "estimado",
    category: "musica",
    ownerApp: null,
    openNow: false,
    disposable: true,
    disposableScore: 51,
    reasons: ["Duplicata parcial (mesmo áudio, bitrate menor)", "Pasta Downloads"],
    tags: ["podcast", "downloads"],
    thumb: "audio",
    meta: {
      Duração: "48 min",
      Bitrate: "128 kbps",
      "Original": "Ep. 118 · 320 kbps",
    },
  },
  {
    id: "f-014",
    name: "Apresentação final — TCC.pptx",
    path: "B:\\Trabalho\\TCC\\Apresentação final — TCC.pptx",
    volume: "B:",
    kind: "documento",
    size: 42_140_880,
    modified: "2026-09-19T16:40:00-03:00",
    lastUse: "2026-11-22T10:15:00-03:00",
    accuracy: "verificado",
    category: "trabalho",
    ownerApp: "Microsoft PowerPoint",
    openNow: false,
    disposable: false,
    tags: ["TCC", "apresentação"],
    thumb: "sheet",
    meta: {
      Slides: "34",
      Autor: "André Nunes",
      "Modelo": "DiskMind interno",
    },
  },
  {
    id: "f-015",
    name: "node_modules — app antigo",
    path: "C:\\Users\\andre\\Projetos\\app-antigo\\node_modules",
    volume: "C:",
    kind: "arquivo",
    size: 3_902_111_744,
    modified: "2025-04-03T14:00:00-03:00",
    lastUse: "2025-04-03T14:00:00-03:00",
    accuracy: "estimado",
    category: "desenvolvimento",
    ownerApp: null,
    openNow: false,
    disposable: true,
    disposableScore: 88,
    reasons: [
      "Dependências reinstaláveis com um comando",
      "Pasta pai sem commits há 610 dias",
      "Código-fonte já enviado para o GitHub",
    ],
    tags: ["node_modules", "reinstalável"],
    thumb: "folder",
    meta: {
      Pacotes: "1.284",
      "Dá para baixar de novo": "Sim, com um comando",
      "Pasta pai": "app-antigo",
    },
  },
  {
    id: "f-016",
    name: "Windows\\System32\\drivers\\etc\\hosts",
    path: "C:\\Windows\\System32\\drivers\\etc\\hosts",
    volume: "C:",
    kind: "arquivo",
    size: 1_248,
    modified: "2026-02-04T09:00:00-03:00",
    lastUse: "2026-12-08T08:12:00-03:00",
    accuracy: "estimado",
    category: "sem-categoria",
    ownerApp: "svchost.exe",
    openNow: false,
    disposable: false,
    protectedPath: true,
    tags: ["sistema", "protegido"],
    thumb: "sys",
    meta: {
      "É protegida?": "Sim, é uma pasta do sistema",
      "Política": "Nunca entra em limpeza ou organização",
    },
  },
];

export const disposableReasons = [
  {
    id: "dup",
    label: "Duplicatas exatas",
    count: 812,
    size: 14_402_000_000,
    hint: "conteúdo idêntico",
    confidence: "verificado" as Accuracy,
  },
  {
    id: "stale",
    label: "Sem uso há mais de 2 anos",
    count: 1_284,
    size: 61_180_000_000,
    hint: "Estimativa composta",
    confidence: "estimado" as Accuracy,
  },
  {
    id: "installers",
    label: "Instaladores obsoletos",
    count: 74,
    size: 9_610_000_000,
    hint: "Programa já instalado em versão nova",
    confidence: "verificado" as Accuracy,
  },
  {
    id: "rebuild",
    label: "Reinstalável / cache",
    count: 331,
    size: 18_742_000_000,
    hint: "node_modules, .cache, build",
    confidence: "estimado" as Accuracy,
  },
  {
    id: "downloads",
    label: "Downloads esquecidos",
    count: 402,
    size: 6_220_000_000,
    hint: "Pasta Downloads, nunca reaberto",
    confidence: "estimado" as Accuracy,
  },
];

export interface PlanItem {
  fileId: string;
  action: "apagar" | "mover";
  target?: string;
}

export interface Plan {
  id: string;
  name: string;
  createdAt: string;
  status: "rascunho" | "aguardando" | "executado" | "desfeito" | "cancelado";
  items: PlanItem[];
  freedOrMoved: number;
  volumes: string[];
  conflicts: string[];
  warnings: string[];
  confirmedAt?: string;
  executedAt?: string;
  undoneAt?: string;
  token?: string;
  origin: "humano" | "agente";
  secondConfirm?: boolean;
}

export const plans: Plan[] = [
  {
    id: "plan-004",
    name: "Limpeza de duplicatas e instaladores",
    createdAt: "2026-12-08T14:22:00-03:00",
    status: "aguardando",
    items: [
      { fileId: "f-003", action: "apagar" },
      { fileId: "f-006", action: "apagar" },
      { fileId: "f-013", action: "apagar" },
      { fileId: "f-015", action: "apagar" },
    ],
    freedOrMoved: 7_266_678_784,
    volumes: ["C:", "B:"],
    conflicts: [],
    warnings: ["1 item está aberto por outro programa e será pulado: nenhum"],
    origin: "humano",
    secondConfirm: true,
  },
  {
    id: "plan-003",
    name: "Mover cursos para o HD externo",
    createdAt: "2026-12-08T09:10:00-03:00",
    status: "executado",
    items: [
      { fileId: "f-008", action: "mover", target: "B:\\Cursos\\" },
      { fileId: "f-014", action: "mover", target: "B:\\Trabalho\\Arquivo\\" },
    ],
    freedOrMoved: 2_040_256_080,
    volumes: ["B:"],
    conflicts: ["“Apresentação final — TCC.pptx” já existia em B:\\Trabalho\\Arquivo — renomeado para (1)"],
    warnings: [],
    origin: "humano",
    confirmedAt: "2026-12-08T09:12:00-03:00",
    executedAt: "2026-12-08T09:19:00-03:00",
    token: "tok_9f1c…e3a2 · gasto",
  },
  {
    id: "plan-002",
    name: "Sugestão do agente — capturas duplicadas",
    createdAt: "2026-12-07T18:40:00-03:00",
    status: "cancelado",
    items: [{ fileId: "f-002", action: "apagar" }],
    freedOrMoved: 1_204_811,
    volumes: ["C:"],
    conflicts: [],
    warnings: ["Cancelado: você pediu para manter as capturas de novembro"],
    origin: "agente",
    token: "tok_71bb…0c94 · revogado",
  },
  {
    id: "plan-001",
    name: "Notas fiscais antigas para Documentos",
    createdAt: "2026-12-06T11:02:00-03:00",
    status: "desfeito",
    items: [{ fileId: "f-012", action: "mover", target: "B:\\Trabalho\\Documentos\\" }],
    freedOrMoved: 184_320,
    volumes: ["C:", "B:"],
    conflicts: [],
    warnings: [],
    origin: "humano",
    confirmedAt: "2026-12-06T11:04:00-03:00",
    executedAt: "2026-12-06T11:06:00-03:00",
    undoneAt: "2026-12-06T16:20:00-03:00",
    token: "tok_44de…77b1 · gasto",
  },
];

export interface Capability {
  id: string;
  name: string;
  plain: string;
  noAdmin: string;
  risk: "nenhum" | "baixo" | "médio";
  reversible: string;
  scope: string;
  status: "concedida" | "disponível" | "indisponível";
  grantedUntil?: string;
  expiresIn?: string;
  what: string;
  impact: string;
  why: string;
  ifRefuse: string;
}

export const capabilities: Capability[] = [
  {
    id: "ReadMft",
    name: "Ler índice do disco (MFT)",
    plain: "Mapear todos os arquivos do disco em segundos",
    noAdmin: "Varredura normal, mais lenta",
    risk: "nenhum",
    reversible: "Sim — nada é alterado",
    scope: "Volume C:",
    status: "concedida",
    grantedUntil: "2026-12-08T19:42:00-03:00",
    expiresIn: "sessão termina em 41 min",
    what:
      "O DiskMind vai ler a lista de índice interna do disco C: para mapear todos os arquivos em segundos.",
    impact:
      "Nada será alterado, movido ou apagado. Só leitura. O computador pode ficar um pouco mais lento por cerca de 1 minuto.",
    why: "O Windows só permite essa leitura a administradores.",
    ifRefuse: "A varredura continua funcionando, só mais lenta (selo Estimado).",
  },
  {
    id: "ReadUsnJournal",
    name: "Ler diário de mudanças (USN)",
    plain: "Saber o que mudou desde a última varredura sem reler tudo",
    noAdmin: "Reler pastas e comparar",
    risk: "nenhum",
    reversible: "Sim — nada é alterado",
    scope: "Volume C:",
    status: "concedida",
    grantedUntil: "2026-12-08T19:42:00-03:00",
    expiresIn: "sessão termina em 41 min",
    what: "O DiskMind vai ler o diário de alterações do volume C: para atualizar o inventário sem varrer tudo de novo.",
    impact: "Só leitura. A varredura incremental fica muito mais rápida.",
    why: "O Windows só libera o diário de mudanças para administradores.",
    ifRefuse: "A varredura incremental funciona, comparando pasta por pasta.",
  },
  {
    id: "EnumerateAllHandles",
    name: "Ver arquivos abertos por todos os usuários",
    plain: "Saber quais programas estão usando arquivos",
    noAdmin: "Só o que o seu usuário enxerga",
    risk: "baixo",
    reversible: "Sim — nada é alterado",
    scope: "Sessão atual",
    status: "disponível",
    what: "O DiskMind vai listar quais programas mantêm arquivos abertos, incluindo de outros usuários do computador.",
    impact: "Só leitura, por alguns segundos. Evita apagar um arquivo em uso.",
    why: "Só administradores enxergam processos de outros usuários.",
    ifRefuse: "O DiskMind segue com a lista parcial; um arquivo em uso pode não ser detectado.",
  },
  {
    id: "ReadPrefetch",
    name: "Ler histórico de execução de programas",
    plain: "Ver quando cada programa foi aberto",
    noAdmin: "Estimativa por outras fontes",
    risk: "baixo",
    reversible: "Sim — nada é alterado",
    scope: "C:\\Windows\\Prefetch",
    status: "disponível",
    what: "O DiskMind vai ler os arquivos de Prefetch para estimar quando cada programa foi executado pela última vez.",
    impact: "Só leitura. Melhora a estimativa de “último uso”.",
    why: "A pasta Prefetch é restrita a administradores.",
    ifRefuse: "O último uso continua estimado por data de modificação.",
  },
  {
    id: "TraceFileIoEtw",
    name: "Observar uso de arquivos em tempo real",
    plain: "Ver o uso de arquivos acontecendo, ao vivo",
    noAdmin: "Indisponível",
    risk: "médio",
    reversible: "Sim — o rastreio é encerrado ao final",
    scope: "Sessão atual",
    status: "indisponível",
    what: "O DiskMind vai observar, em tempo real, quais arquivos são lidos e gravados, com rastreio ETW.",
    impact: "Pode aumentar o uso de CPU durante o rastreio. O rastreio é encerrado automaticamente.",
    why: "Rastreio de eventos do sistema exige administrador.",
    ifRefuse: "O recurso fica indisponível. Nenhuma outra função é afetada.",
  },
];

export const auditLog = [
  {
    at: "2026-12-08T14:02:31-03:00",
    capability: "ReadMft",
    scope: "C:",
    result: "sucesso",
    duration: "38 s",
    pid: 18_244,
  },
  {
    at: "2026-12-08T14:02:12-03:00",
    capability: "ReadUsnJournal",
    scope: "C:",
    result: "sucesso",
    duration: "4,1 s",
    pid: 18_244,
  },
  {
    at: "2026-12-07T09:44:02-03:00",
    capability: "ReadMft",
    scope: "B:",
    result: "recusado (token expirado)",
    duration: "—",
    pid: null,
  },
  {
    at: "2026-12-06T11:03:55-03:00",
    capability: "EnumerateAllHandles",
    scope: "Sessão",
    result: "sucesso",
    duration: "2,7 s",
    pid: 17_901,
  },
];

export const rules = [
  {
    id: "r1",
    label: "*.psd e *.ai em Trabalho\\Design vão para Design",
    kind: "extensão + caminho",
    matches: 412,
    origin: "usuário",
    enabled: true,
  },
  {
    id: "r2",
    label: "Arquivos em Downloads\\Instaladores acima de 500 MB vão para Instaladores",
    kind: "caminho + tamanho",
    matches: 74,
    origin: "usuário",
    enabled: true,
  },
  {
    id: "r3",
    label: "Fotos com “IMG_” em DCIM vão para Fotos",
    kind: "nome + caminho",
    matches: 12_884,
    origin: "automática",
    enabled: true,
  },
  {
    id: "r4",
    label: "Pastas com steamapps ou Epic Games vão para Jogos",
    kind: "caminho + app dono",
    matches: 21,
    origin: "automática",
    enabled: true,
  },
  {
    id: "r5",
    label: "Arquivos com “contrato” no nome vão para Trabalho\\Contratos",
    kind: "conteúdo do nome",
    matches: 38,
    origin: "sugestão",
    enabled: false,
  },
];

export const scanJobs = [
  {
    id: "job-9",
    label: "Varredura incremental — C:",
    state: "executando" as const,
    progress: 0.68,
    detail: "412.884 de 607.000 itens · 8s restantes",
    threads: 8,
  },
  {
    id: "job-8",
    label: "Varredura completa — B:",
    state: "pausada" as const,
    progress: 0.31,
    detail: "Pausada por você às 13:58 · retoma de onde parou",
    threads: 1,
  },
  {
    id: "job-7",
    label: "Encontrando cópias repetidas",
    state: "concluída" as const,
    progress: 1,
    detail: "812 duplicatas exatas em 1.284 grupos · 38 min",
    threads: 4,
  },
];

export const activityFeed = [
  {
    at: "há 4 min",
    kind: "scan",
    text: "Varredura incremental do C: iniciou com MFT",
    detail: "Lendo índice do disco — 412.884 itens mapeados",
  },
  {
    at: "há 22 min",
    kind: "plan",
    text: "Plano “Limpeza de duplicatas e instaladores” preparado",
    detail: "4 itens · 6,8 GB · aguardando sua confirmação",
  },
  {
    at: "há 5 h",
    kind: "exec",
    text: "Plano “Mover cursos para o HD externo” executado",
    detail: "2 itens movidos · histórico permite desfazer",
  },
  {
    at: "ontem",
    kind: "priv",
    text: "Admin da sessão concedido (ReadMft, ReadUsnJournal)",
    detail: "Expira em 41 min · revogar a qualquer momento",
  },
  {
    at: "ontem",
    kind: "agent",
    text: "Agente sugeriu apagar 1 captura duplicada",
    detail: "Sugestão recusada por você — nada foi apagado",
  },
];

export const trustNotes = [
  { label: "Tamanhos", value: "Verificado", why: "Veio da MFT, não de varredura de pastas." },
  { label: "Último uso", value: "Estimado", why: "O Windows desliga o registro de último acesso." },
  { label: "Quem usa", value: "Estimado", why: "Sessão sem admin só enxerga o seu usuário." },
  { label: "Cópias repetidas", value: "Verificado", why: "Comparação pelo conteúdo do arquivo." },
];
