import type { IconName } from "../components/Icons";
import type { ModuleId } from "./modules";

export interface GuideStep {
  text: string;
  /** para onde o passo leva, quando faz sentido */
  to?: ModuleId;
}

export interface GuideTopic {
  id: string;
  title: string;
  icon: IconName;
  module: ModuleId;
  summary: string;
  steps: GuideStep[];
  tip?: string;
  warning?: string;
}

/**
 * O Guia é escrito em linguagem de uso, não de tecnologia.
 * Regra de redação: se uma frase explica *como* algo foi feito por dentro,
 * ela não entra aqui.
 */
export const GUIDE_TOPICS: GuideTopic[] = [
  {
    id: "primeiros-passos",
    title: "Comece por aqui",
    icon: "play",
    module: "visao",
    summary: "Três passos para o DiskMind conhecer os seus arquivos.",
    steps: [
      { text: "Abra Meus espaços e confira se todos os seus discos e o pendrive aparecem.", to: "espacos" },
      { text: "Toque em Iniciar busca no espaço que quiser conhecer. Pode deixar rodando: ele pausa sozinho quando o computador está ocupado.", to: "espacos" },
      { text: "Quando a busca terminar, abra a Visão geral. É ali que você vê o que ocupa mais espaço.", to: "visao" },
    ],
    tip: "Na primeira vez demora alguns minutos. Depois, a busca fica bem mais rápida porque o DiskMind só confere o que mudou.",
  },
  {
    id: "encontrar-espaco",
    title: "Descobrir o que ocupa espaço",
    icon: "pie",
    module: "visao",
    summary: "Veja os maiores itens e as pastas mais pesadas do seu computador.",
    steps: [
      { text: "Abra a Visão geral e olhe os cartões do topo: espaço em uso, itens encontrados e o que pode sair.", to: "visao" },
      { text: "Role até Ocupação por assunto e clique em um assunto para ver do que ele é feito.", to: "assuntos" },
      { text: "Quer ver dentro das pastas? Abra Arquivos, escolha a pasta na coluna da esquerda e ordene por Tamanho.", to: "arquivos" },
    ],
    tip: "Toque na miniatura de qualquer arquivo para ver o conteúdo antes de decidir qualquer coisa.",
  },
  {
    id: "navegar-arquivos",
    title: "Navegar pelos arquivos",
    icon: "folder-tree",
    module: "arquivos",
    summary: "Andar pelas pastas e conferir o que tem dentro, com prévia.",
    steps: [
      { text: "Abra Arquivos. A coluna da esquerda mostra as suas pastas; a direita, o que tem dentro.", to: "arquivos" },
      { text: "Use a caixa Filtrar nesta pasta para achar algo pelo nome, ou os botões de assunto para ver só uma coisa.", to: "arquivos" },
      { text: "Toque em qualquer linha para abrir a prévia: foto, documento, vídeo ou música aparecem ali mesmo.", to: "arquivos" },
      { text: "Na prévia, escolha Manter, Mover… ou Apagar…. Nada acontece na hora: você sempre confirma depois.", to: "arquivos" },
    ],
    tip: "A prévia serve para você decidir com o conteúdo à vista, em vez de decidir pelo nome do arquivo.",
  },
  {
    id: "criar-assunto",
    title: "Criar um assunto e escolher a cor",
    icon: "tags",
    module: "assuntos",
    summary: "Junte arquivos por assunto — e pinte cada assunto do seu jeito.",
    steps: [
      { text: "Abra Assuntos e toque em Novo assunto.", to: "assuntos" },
      { text: "Dê um nome (por exemplo, “Faculdade”), escolha um ícone e uma cor para ele.", to: "assuntos" },
      { text: "Diga o que entra nesse assunto: por tipo de arquivo, por pasta ou por uma palavra no nome.", to: "assuntos" },
      { text: "Pronto: os arquivos aparecem no assunto e a cor acompanha ele por toda a aplicação.", to: "assuntos" },
    ],
    tip: "Você pode mudar a cor de qualquer assunto depois, em Aparência → Cores dos assuntos. Nada é movido no disco quando você muda uma cor.",
  },
  {
    id: "limpeza",
    title: "Ver o que pode sair",
    icon: "trash",
    module: "limpeza",
    summary: "Sugestões de limpeza com o motivo escrito em cada uma.",
    steps: [
      { text: "Abra Limpeza. Os cartões do topo mostram os motivos: cópias repetidas, arquivos parados, sobras de instalação…", to: "limpeza" },
      { text: "Toque em um cartão para ver só aqueles itens, ou use a barra de pontuação para ver os mais evidentes.", to: "limpeza" },
      { text: "Confira o conteúdo na prévia e marque o que concorda em tirar.", to: "limpeza" },
      { text: "Toque em Preparar plano. Você vai ver exatamente o que sai e quanto espaço volta — e só então confirma.", to: "organizar" },
    ],
    warning: "Nada é apagado por conta própria. Toda sugestão precisa da sua confirmação, e os itens sempre vão para a Lixeira.",
  },
  {
    id: "organizar",
    title: "Mover ou apagar com segurança",
    icon: "plan",
    module: "organizar",
    summary: "O caminho é sempre: ver, confirmar, executar — e poder desfazer.",
    steps: [
      { text: "Abra Organizar. Aqui ficam os planos que você preparou e o histórico do que já foi feito.", to: "organizar" },
      { text: "Escolha um plano e leia a lista de itens. Toque na miniatura se quiser conferir algum.", to: "organizar" },
      { text: "Toque em Confirmar e executar. Para planos grandes, o DiskMind pede uma segunda confirmação.", to: "organizar" },
      { text: "Se mudar de ideia depois, use Desfazer: o que foi movido volta para o lugar.", to: "organizar" },
    ],
    tip: "Se um arquivo mudou ou está aberto em outro programa, ele é deixado de lado na hora de executar. Você vê isso na lista.",
  },
  {
    id: "permissoes",
    title: "Quando o DiskMind pede mais acesso",
    icon: "shield",
    module: "permissao",
    summary: "Algumas leituras o Windows só libera com a sua autorização.",
    steps: [
      { text: "Se aparecer um pedido de permissão, leia o cartão: ele explica o que vai ser feito, o impacto e o que muda se você recusar.", to: "permissao" },
      { text: "Escolha Autorizar só desta vez, Autorizar nesta sessão ou Agora não.", to: "permissao" },
      { text: "Pode revogar quando quiser, na mesma tela. O acesso termina na hora.", to: "permissao" },
    ],
    tip: "Recusar não quebra o programa: ele continua funcionando, só com algumas informações marcadas como Estimado.",
  },
  {
    id: "cores",
    title: "Mudar as cores da aplicação",
    icon: "palette",
    module: "aparencia",
    summary: "Escolha a cor principal, o tom do fundo e as cores dos assuntos.",
    steps: [
      { text: "Abra Aparência.", to: "aparencia" },
      { text: "Escolha uma cor pronta ou toque em Escolher outra cor para usar a sua.", to: "aparencia" },
      { text: "Ajuste o tom do fundo, os cantos e o tamanho do texto do jeito que for mais confortável.", to: "aparencia" },
      { text: "Em Cores dos assuntos, pinte cada assunto. A mudança vale só para você e não mexe em nenhum arquivo.", to: "aparencia" },
    ],
    tip: "O modo claro e o escuro guardam cores separadas: você pode ter um azul no claro e um dourado no escuro. Use Seguir o computador para trocar sozinho.",
  },
  {
    id: "personalizar-navegacao",
    title: "Deixar a navegação do seu jeito",
    icon: "sliders",
    module: "config",
    summary: "Mostre só as partes do DiskMind que você usa.",
    steps: [
      { text: "Abra Configurações → Navegação.", to: "config" },
      { text: "Desligue o que você não usa. A parte some do menu na hora, sem perder nada.", to: "config" },
      { text: "Quer de volta? Ligue outra vez. Guia e Configurações ficam sempre disponíveis.", to: "config" },
    ],
    tip: "Se você só quer organizar arquivos, pode ficar apenas com Arquivos, Limpeza e Organizar.",
  },
  {
    id: "busca",
    title: "Buscar rápido",
    icon: "search",
    module: "arquivos",
    summary: "Ache um arquivo pelo nome, pela pasta ou por uma marca.",
    steps: [
      { text: "Aperte Ctrl K em qualquer tela e digite o que procura.", to: "arquivos" },
      { text: "Escolha um resultado para abrir a prévia, ou vá para Arquivos para continuar filtrando.", to: "arquivos" },
    ],
  },
];
