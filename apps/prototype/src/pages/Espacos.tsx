import { useState } from "react";
import { Card, CardHead, Bar, Alert } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { useStore } from "../lib/store";
import { volumes } from "../data/mock";
import { formatBytes, formatDate } from "../lib/format";
import { ArvoreDoDisco } from "../components/ArvoreDoDisco";

const kindIcon = (kind: string): IconName =>
  kind.includes("SSD") ? "zap" : kind.includes("HD") ? "hard-drive" : kind.includes("Pendrive") ? "drive" : "cloud";

const nomeAmigavel = (v: (typeof volumes)[number]) =>
  v.id === "OD" ? "OneDrive" : v.label.replace(/\s*\(.*\)$/, "");

export function Espacos() {
  const { toast, go } = useStore();
  const [selected, setSelected] = useState("C:");

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Meus espaços</p>
          <h1 className="page-title">Onde ficam os seus arquivos</h1>
          <p className="page-sub">
            Seus discos, o pendrive e a nuvem, com o quanto ainda cabe em cada um. Você pode procurar
            arquivos em qualquer espaço — e continua usando o computador enquanto isso.
          </p>
        </div>
        <div className="page-head__actions">
          <button
            className="btn btn--quiet"
            onClick={() =>
              toast({
                tone: "info",
                title: "Lista atualizada",
                body: "Se você conectou um pendrive ou HD agora, ele aparece aqui.",
              })
            }
          >
            <Icon name="refresh" size={14} /> Atualizar lista
          </button>
          <button
            className="btn btn--primary"
            onClick={() =>
              toast({
                tone: "ok",
                title: "Busca começou",
                body: "Você pode continuar usando o computador. A busca pausa sozinha se precisar.",
              })
            }
          >
            <Icon name="scan" size={14} /> Procurar em todos
          </button>
        </div>
      </div>

      <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(268px, 1fr))" }}>
        {volumes.map((v) => {
          const used = v.total - v.free;
          const pct = used / v.total;
          const isSel = selected === v.id;
          return (
            <button
              key={v.id}
              className="volume"
              aria-pressed={isSel}
              onClick={() => setSelected(v.id)}
              style={isSel ? { borderColor: "var(--primary)", boxShadow: "var(--shadow-md)" } : undefined}
            >
              <div className="volume__top">
                <span className="volume__icon">
                  <Icon name={kindIcon(v.kind)} size={18} />
                </span>
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div className="volume__name">
                    {nomeAmigavel(v)}
                    {isSel && <Icon name="check-circle" size={13} style={{ color: "var(--primary)" }} />}
                  </div>
                  <div className="volume__meta">
                    <span className="mono">{v.id}</span>
                    <span>·</span>
                    <span>{v.kind}</span>
                  </div>
                </div>
              </div>

              {v.id === "OD" ? (
                <div className="small muted" style={{ fontSize: "var(--fs-xs)" }}>
                  Arquivos que estão só na nuvem não são baixados durante a busca.
                </div>
              ) : (
                <>
                  <Bar value={pct} tone={pct > 0.9 ? "danger" : pct > 0.75 ? "warn" : undefined} size="lg" />
                  <div className="volume__nums">
                    <span>
                      <strong>{formatBytes(used, 1)}</strong> de {formatBytes(v.total, 0)}
                    </span>
                    <span>{formatBytes(v.free, 1)} livres</span>
                  </div>
                </>
              )}

              <div
                className="volume__meta"
                style={{ justifyContent: "space-between", borderTop: "1px dashed var(--divider)", paddingTop: 8 }}
              >
                <span className="row-gap" style={{ gap: 5 }}>
                  <Icon name="clock" size={11} />
                  {v.scannedAt ? `Buscado em ${formatDate(v.scannedAt, false)}` : "Ainda não buscado"}
                </span>
                {v.scannedAt ? (
                  <span className="badge badge--ok">em dia</span>
                ) : (
                  <span className="badge badge--warn">pendente</span>
                )}
              </div>
            </button>
          );
        })}
      </div>

      {/* A árvore do disco de verdade. Fica antes dos detalhes porque é a
          pergunta que a pessoa faz primeiro: "o que está ocupando espaço?". */}
      <ArvoreDoDisco />

      <div className="grid grid--2">
        <Card>
          <CardHead
            title={`Detalhes de ${selected}`}
            icon="drive"
            actions={
              <button className="btn btn--sm btn--quiet" onClick={() => go("arquivos")}>
                <Icon name="folder-tree" size={13} /> Ver arquivos
              </button>
            }
          />
          <div className="card__body">
            {(() => {
              const v = volumes.find((x) => x.id === selected)!;
              const used = v.total - v.free;
              return (
                <div className="stack" style={{ gap: 14 }}>
                  <dl className="meta-list">
                    <div><dt>Nome</dt><dd>{nomeAmigavel(v)}</dd></div>
                    <div><dt>Identificação</dt><dd className="mono">{v.id}</dd></div>
                    <div><dt>Tipo</dt><dd>{v.kind}</dd></div>
                    <div><dt>Capacidade</dt><dd>{formatBytes(v.total, 0)}</dd></div>
                    <div><dt>Em uso</dt><dd>{formatBytes(used, 1)}</dd></div>
                    <div><dt>Livre</dt><dd>{formatBytes(v.free, 1)}</dd></div>
                    <div><dt>Última busca</dt><dd>{formatDate(v.scannedAt)}</dd></div>
                  </dl>
                  <Alert tone="info" icon="lock">
                    <b>Algumas pastas são só para ver.</b>
                    <p>
                      Pastas do sistema, a raiz do disco e a pasta do próprio Guilume aparecem na lista,
                      mas nunca entram em uma organização.
                    </p>
                  </Alert>
                </div>
              );
            })()}
          </div>
        </Card>

        <Card>
          <CardHead title="Como a busca se comporta" sub="Ela nunca atrapalha o seu trabalho" icon="scan" />
          <div className="card__body" style={{ display: "grid", gap: 12 }}>
            {[
              {
                t: "Pode usar o computador",
                d: "A busca roda em segundo plano e pausa quando a máquina está ocupada.",
                icon: "monitor" as IconName,
                tone: "ok" as const,
              },
              {
                t: "Discos externos vão com calma",
                d: "Pendrives e HDs são lidos mais devagar de propósito, para não travar.",
                icon: "hard-drive" as IconName,
                tone: "primary" as const,
              },
              {
                t: "Pastas sem permissão são puladas",
                d: "Nada quebra: o Guilume anota e segue em frente.",
                icon: "ban" as IconName,
                tone: "warn" as const,
              },
              {
                t: "Atalhos não são seguidos",
                d: "Isso evita contar o mesmo arquivo duas vezes.",
                icon: "link" as IconName,
                tone: "muted" as const,
              },
            ].map((row) => (
              <div key={row.t} className="row-gap" style={{ alignItems: "flex-start", gap: 10 }}>
                <span
                  className="list__icon"
                  style={{
                    width: 28,
                    height: 28,
                    background:
                      row.tone === "ok"
                        ? "var(--ok-soft)"
                        : row.tone === "warn"
                          ? "var(--warn-soft)"
                          : row.tone === "primary"
                            ? "var(--primary-soft)"
                            : "var(--surface-3)",
                    color:
                      row.tone === "ok"
                        ? "var(--ok)"
                        : row.tone === "warn"
                          ? "var(--warn)"
                          : row.tone === "primary"
                            ? "var(--primary)"
                            : "var(--text-muted)",
                  }}
                >
                  <Icon name={row.icon} size={14} />
                </span>
                <div>
                  <div className="small" style={{ fontWeight: 600 }}>{row.t}</div>
                  <div className="tiny muted">{row.d}</div>
                </div>
              </div>
            ))}
          </div>
        </Card>
      </div>
    </div>
  );
}
