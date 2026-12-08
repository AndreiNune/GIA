import { useMemo } from "react";
import { Card, CardHead, Alert, Bar } from "./ui";
import { Icon } from "./Icons";
import { useStore } from "../lib/store";
import { formatBytes, formatNumber } from "../lib/format";
import { conteudoDaPasta, idadeDoRetrato } from "../lib/retrato";

/**
 * A árvore do disco de verdade, navegável.
 *
 * ## A regra que este componente respeita
 *
 * Ele **só mostra**. Não apaga, não move, não marca nada para apagar. Clicar
 * numa pasta abre a pasta; nada mais. A decisão continua sendo da pessoa, na
 * tela de limpeza, com plano visível e confirmação — e enquanto a interface é
 * protótipo, nenhuma ação daqui chega ao disco.
 *
 * ## Por que avisa quando os números são de exemplo
 *
 * Se o retrato não existe, o Guilume ainda não leu o computador. Mostrar os
 * dados de exemplo sem dizer isso faria a pessoa achar que aqueles 393 GB são
 * dela. O aviso é parte do componente, não um detalhe: número sem procedência é
 * pior que número nenhum.
 */
export function ArvoreDoDisco() {
  const { origem, carregando, pastaAberta, abrirPasta, subirPasta, recarregarRetrato } =
    useStore();

  const filhos = useMemo(
    () => (pastaAberta ? conteudoDaPasta(pastaAberta) : []),
    [pastaAberta],
  );

  if (carregando) {
    return (
      <Card>
        <div className="row-gap" style={{ gap: 8, color: "var(--text-muted)" }}>
          <Icon name="refresh" size={14} /> Lendo o retrato do disco…
        </div>
      </Card>
    );
  }

  if (!origem) return null;

  if (origem.tipo === "exemplo") {
    return (
      <Alert tone="info" icon="info">
        <div style={{ display: "grid", gap: 8 }}>
          <b>Números de exemplo</b>
          <span>{origem.motivo}</span>
          <div className="row-gap" style={{ gap: 8 }}>
            <button className="btn btn--sm btn--quiet" onClick={recarregarRetrato}>
              <Icon name="refresh" size={13} /> Tentar de novo
            </button>
            <span className="tiny faint">
              Até lá, as pastas abaixo são inventadas e servem só para você ver o formato.
            </span>
          </div>
        </div>
      </Alert>
    );
  }

  const { retrato } = origem;
  const raiz = retrato.arvore;
  const atual = pastaAberta ?? raiz;
  const naRaiz = atual.caminho.toLowerCase() === raiz.caminho.toLowerCase();
  const livre = retrato.disco.livre;
  const usado = Math.max(0, retrato.disco.total - livre);

  return (
    <Card>
      <CardHead
        title="O que ocupa o seu disco"
        sub={`Números de ${idadeDoRetrato(retrato.gerado_em)} · nada aqui é apagado, só mostrado`}
        actions={
          <button className="btn btn--sm btn--quiet" onClick={recarregarRetrato}>
            <Icon name="refresh" size={13} /> Atualizar
          </button>
        }
      />

      <div style={{ display: "grid", gap: 10, padding: "0 var(--sp-4) var(--sp-4)" }}>
        {/* Caminho: voltar + onde estou */}
        <div className="row-gap" style={{ gap: 8, minWidth: 0 }}>
          <button
            className="btn btn--sm btn--quiet"
            onClick={subirPasta}
            disabled={naRaiz}
            aria-label="Voltar para a pasta acima"
          >
            <Icon name="chevron-left" size={13} /> Acima
          </button>
          <span
            className="mono small"
            style={{
              color: "var(--text-muted)",
              overflow: "hidden",
              textOverflow: "ellipsis",
              whiteSpace: "nowrap",
              minWidth: 0,
            }}
            title={atual.caminho}
          >
            {atual.caminho}
          </span>
          <span className="right tiny faint nowrap">
            {formatBytes(atual.total)} em {formatNumber(atual.arquivos)} arquivo(s)
          </span>
        </div>

        {/* Quanto do disco está usado — o mesmo número que o Windows mostra */}
        <div style={{ display: "grid", gap: 4 }}>
          <Bar value={usado / Math.max(1, retrato.disco.total)} />
          <div className="row-gap tiny faint" style={{ gap: 6 }}>
            <span>{formatBytes(usado)} usados</span>
            <span>·</span>
            <span>{formatBytes(livre)} livres de {formatBytes(retrato.disco.total)}</span>
          </div>
        </div>

        {/* As pastas desta pasta */}
        {filhos.length === 0 ? (
          <p className="small muted" style={{ margin: 0 }}>
            Esta pasta não tem subpastas com arquivos. Seus arquivos ficam nas pastas acima.
          </p>
        ) : (
          <div style={{ display: "grid", gap: 2 }}>
            {filhos.slice(0, 24).map((filho) => {
              const parte = filho.total / Math.max(1, atual.total);
              return (
                <button
                  key={filho.caminho}
                  onClick={() => abrirPasta(filho.caminho)}
                  className="nav-item"
                  style={{ gap: 9, padding: "6px 8px", alignItems: "flex-start" }}
                  title={`${filho.caminho}\n${formatBytes(filho.total)}`}
                >
                  <span className="nav-item__icon" style={{ marginTop: 1 }}>
                    <Icon name={filho.protegida ? "lock" : "folder"} size={14} />
                  </span>
                  <span style={{ flex: 1, minWidth: 0, display: "grid", gap: 3, textAlign: "left" }}>
                    <span
                      style={{
                        overflow: "hidden",
                        textOverflow: "ellipsis",
                        whiteSpace: "nowrap",
                        fontSize: "var(--fs-xs)",
                      }}
                    >
                      {filho.nome}
                      {filho.protegida && (
                        <span className="tiny faint" style={{ marginLeft: 6 }}>
                          de programa
                        </span>
                      )}
                    </span>
                    <Bar value={parte} />
                  </span>
                  <span className="tiny faint mono nowrap" style={{ marginTop: 1 }}>
                    {formatBytes(filho.total)}
                  </span>
                </button>
              );
            })}
            {filhos.length > 24 && (
              <span className="tiny faint">
                e mais {formatNumber(filhos.length - 24)} pasta(s) aqui dentro
              </span>
            )}
          </div>
        )}
      </div>
    </Card>
  );
}
