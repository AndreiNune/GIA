/**
 * O retrato do disco de verdade.
 *
 * ## De onde vem
 *
 * `guilume retrato C:` grava `retrato-C.json` em `apps/prototype/public/`. O
 * arquivo é **somente leitura**: a janela lê, nunca escreve. Isso mantém a regra
 * de ouro do Guilume mesmo enquanto a interface é protótipo — nada que a tela
 * faça pode apagar ou mover arquivo, porque a tela não tem como.
 *
 * ## Por que não ler o banco direto
 *
 * O banco é SQLite local e a janela roda no navegador. Abrir o banco dali exigiria
 * um servidor no meio, ou seja, uma peça a mais para quebrar e uma porta a mais
 * aberta. O arquivo resolve com o que o navegador já sabe fazer.
 *
 * ## O que acontece quando o arquivo não existe
 *
 * Nada quebra. A tela continua com os dados de exemplo e mostra um aviso
 * honesto: "estes números são de exemplo". Mostrar exemplo sem avisar seria pior
 * que não mostrar nada — a pessoa acharia que o Guilume leu o computador dela.
 */

export interface NoDaArvore {
  nome: string;
  caminho: string;
  /** Bytes dos arquivos que estão **direto** nesta pasta. */
  aqui: number;
  /** Bytes desta pasta somando tudo abaixo dela. */
  total: number;
  /** Quantos arquivos abaixo dela, contando subpastas. */
  arquivos: number;
  /** Pasta de sistema, cache ou de programa — não é arquivo da pessoa. */
  protegida: boolean;
  filhos: NoDaArvore[];
}

export interface Retrato {
  /** Versão do formato. Se vier um número que não conhecemos, não confiamos. */
  formato: number;
  /** Milissegundos desde 1970, igual a `Date.now()`. */
  gerado_em: number;
  disco: {
    letra: string;
    rotulo: string;
    total: number;
    livre: number;
    /** Segundos desde 1970 em que `total`/`livre` foram medidos. `0` = não sei. */
    visto_em?: number;
  };
  maiores_pastas: { caminho: string; total: number; arquivos: number }[];
  arvore: NoDaArvore;
}

/** O que a tela precisa saber sobre a origem dos números que está mostrando. */
export type Origem =
  | { tipo: "real"; retrato: Retrato }
  | { tipo: "exemplo"; motivo: string };

const FORMATO_ESPERADO = 1;

/**
 * Tenta carregar o retrato. Nunca lança: um erro vira `Origem` de exemplo com
 * o motivo em português, para a tela poder dizer o que houve.
 */
export async function carregarRetrato(
  letra = "C",
  sinal?: AbortSignal,
): Promise<Origem> {
  const caminho = `/retrato-${letra.toUpperCase()}.json`;

  let texto: string;
  try {
    const resposta = await fetch(caminho, { signal: sinal });
    if (!resposta.ok) {
      return {
        tipo: "exemplo",
        motivo:
          resposta.status === 404
            ? "O Guilume ainda não leu este disco. Rode `guilume retrato C:` e recarregue."
            : `Não consegui abrir o retrato do disco (erro ${resposta.status}).`,
      };
    }
    texto = await resposta.text();
  } catch (erro) {
    if ((erro as Error).name === "AbortError") throw erro;
    return {
      tipo: "exemplo",
      motivo: "Não consegui abrir o retrato do disco.",
    };
  }

  let dados: unknown;
  try {
    dados = JSON.parse(texto);
  } catch {
    // Arquivo pela metade (gravação interrompida) cai aqui. É melhor dizer
    // "não entendi o arquivo" do que mostrar números inventados.
    return {
      tipo: "exemplo",
      motivo: "O retrato do disco está corrompido. Rode `guilume retrato C:` de novo.",
    };
  }

  const conferido = conferir(dados);
  if (!conferido.ok) {
    return { tipo: "exemplo", motivo: conferido.motivo };
  }
  return { tipo: "real", retrato: conferido.retrato };
}

type Conferencia =
  | { ok: true; retrato: Retrato }
  | { ok: false; motivo: string };

/**
 * Confere o que veio antes de mostrar.
 *
 * Um JSON com a forma errada renderiza como tela em branco ou, pior, como número
 * errado. Conferir os campos que a tela usa custa pouco e troca "tela quebrada"
 * por uma frase que a pessoa entende.
 */
function conferir(dados: unknown): Conferencia {
  if (typeof dados !== "object" || dados === null) {
    return { ok: false, motivo: "O retrato do disco não tem o formato esperado." };
  }
  const r = dados as Partial<Retrato>;

  if (r.formato !== FORMATO_ESPERADO) {
    return {
      ok: false,
      motivo:
        "O retrato foi feito por outra versão do Guilume. Rode `guilume retrato C:` de novo.",
    };
  }
  if (!r.arvore || !Array.isArray(r.arvore.filhos)) {
    return { ok: false, motivo: "O retrato do disco está sem a árvore de pastas." };
  }
  if (!r.disco || typeof r.disco.total !== "number") {
    return { ok: false, motivo: "O retrato do disco está sem os dados do disco." };
  }
  if (!Array.isArray(r.maiores_pastas)) {
    return { ok: false, motivo: "O retrato do disco está sem a lista de pastas." };
  }

  return { ok: true, retrato: r as Retrato };
}

/**
 * A árvore não pode ser maior que o disco. Se for, a soma está errada em algum
 * lugar e é melhor avisar do que exibir um número impossível.
 */
export function conferirSomas(retrato: Retrato): string | null {
  if (retrato.arvore.total > retrato.disco.total) {
    return "Os números do retrato não fecham com o tamanho do disco.";
  }
  return null;
}

/** Quanto tempo faz que o retrato foi feito, em linguagem de uso. */
export function idadeDoRetrato(geradoEm: number): string {
  const segundos = Math.max(0, (Date.now() - geradoEm) / 1000);
  if (segundos < 60) return "agora mesmo";
  if (segundos < 3600) {
    const min = Math.floor(segundos / 60);
    return `há ${min} minuto${min === 1 ? "" : "s"}`;
  }
  if (segundos < 86_400) {
    const horas = Math.floor(segundos / 3600);
    return `há ${horas} hora${horas === 1 ? "" : "s"}`;
  }
  const dias = Math.floor(segundos / 86_400);
  return `há ${dias} dia${dias === 1 ? "" : "s"}`;
}

/**
 * Acha um nó da árvore pelo caminho. Usado quando a pessoa clica numa pasta e a
 * tela precisa abrir exatamente aquele lugar.
 */
export function acharNaArvore(
  no: NoDaArvore,
  caminho: string,
): NoDaArvore | null {
  if (no.caminho.toLowerCase() === caminho.toLowerCase()) return no;
  for (const filho of no.filhos) {
    const achado = acharNaArvore(filho, caminho);
    if (achado) return achado;
  }
  return null;
}

/**
 * O caminho da pasta mãe, para a navegação de "voltar".
 *
 * `C:\Users\Ana` → `C:\Users`; `C:\Users` → `C:`. A raiz devolve `null` — não há
 * para onde subir.
 */
export function pastaAcima(caminho: string, letra: string): string | null {
  const raiz = letra.replace(/\\+$/, "");
  const limpo = caminho.replace(/\\+$/, "");
  if (limpo.toLowerCase() === raiz.toLowerCase()) return null;
  const posicao = limpo.lastIndexOf("\\");
  if (posicao === -1) return null;
  const acima = limpo.slice(0, posicao);
  return acima.toLowerCase() === raiz.toLowerCase() ? raiz : acima;
}

/** Os arquivos e pastas de uma pasta, do maior para o menor. */
export function conteudoDaPasta(no: NoDaArvore): NoDaArvore[] {
  return [...no.filhos].sort((a, b) => b.total - a.total);
}

/**
 * Quantos dias desde que o espaço do disco foi medido. `null` quando não se
 * sabe.
 *
 * Isto existe porque espaço livre muda a cada arquivo gravado. "3 GB livres"
 * medido há duas semanas e mostrado sem data é pior que não mostrar: a pessoa
 * acredita no número e decide com ele.
 */
export function idadeDaMedicao(segundos: number | undefined): number | null {
  if (!segundos || segundos <= 0) return null;
  const agora = Date.now() / 1000;
  return Math.max(0, Math.floor((agora - segundos) / 86_400));
}
