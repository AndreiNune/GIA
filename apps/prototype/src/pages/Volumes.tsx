import { useState } from "react";
import { Card, CardHead, Bar, Alert, TrustPill } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { useStore } from "../lib/store";
import { volumes } from "../data/mock";
import { formatBytes, formatDate } from "../lib/format";

const kindIcon = (kind: string): IconName =>
  kind.includes("SSD")
    ? "zap"
    : kind.includes("HD")
      ? "hard-drive"
      : kind.includes("Pendrive")
        ? "drive"
        : "cloud";

export function Volumes() {
  const { toast, go } = useStore();
  const [selected, setSelected] = useState("C:");

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Volumes</p>
          <h1 className="page-title">Discos, pendrives e nuvem</h1>
          <p className="page-sub">
            Cada volume é identificado por um GUID estável — a letra do pendrive muda, o GUID não.
            Varredura de HD ou disco externo usa 1 thread para não travar o computador.
          </p>
        </div>
        <div className="page-head__actions">
          <button
            className="btn btn--quiet"
            onClick={() =>
              toast({
                tone: "info",
                title: "Volumes reprocurados",
                body: "GUID, tipo de unidade, espaço e se é SSD ou HD foram atualizados.",
              })
            }
          >
            <Icon name="refresh" size={14} /> Reprocurar volumes
          </button>
          <button
            className="btn btn--primary"
            onClick={() =>
              toast({
                tone: "ok",
                title: "Varredura agendada",
                body: "Prioridade baixa. Você pode pausar a qualquer momento.",
              })
            }
          >
            <Icon name="scan" size={14} /> Varrer todos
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
                    {v.id}
                    {isSel && <Icon name="check-circle" size={13} style={{ color: "var(--primary)" }} />}
                  </div>
                  <div className="volume__meta">
                    <span>{v.label}</span>
                  </div>
                </div>
                {v.id === "OD" ? (
                  <span className="badge badge--neutral">nuvem</span>
                ) : (
                  <span className="badge badge--neutral">{v.fs}</span>
                )}
              </div>

              {v.id === "OD" ? (
                <div className="small muted" style={{ fontSize: "var(--fs-xs)" }}>
                  Arquivos só na nuvem não são baixados na varredura.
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
                  {v.scannedAt ? `Varrido ${formatDate(v.scannedAt, false)}` : "Nunca varrido"}
                </span>
                <span className="row-gap" style={{ gap: 5 }}>
                  {v.incremental ? (
                    <TrustPill kind="verificado" label="incremental" />
                  ) : v.scannedAt ? (
                    <span className="badge badge--neutral">completa</span>
                  ) : (
                    <span className="badge badge--warn">pendente</span>
                  )}
                </span>
              </div>

              <div className="tiny faint mono" style={{ textAlign: "left" }}>
                GUID {v.guid}
              </div>
            </button>
          );
        })}
      </div>

      <div className="grid grid--2">
        <Card>
          <CardHead
            title={`Detalhes do volume ${selected}`}
            icon="drive"
            actions={
              <button className="btn btn--sm btn--quiet" onClick={() => go("explorador")}>
                <Icon name="folder-tree" size={13} /> Explorar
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
                    <div><dt>Rótulo</dt><dd>{v.label}</dd></div>
                    <div><dt>Sistema de arquivos</dt><dd>{v.fs}</dd></div>
                    <div><dt>Tipo de unidade</dt><dd>{v.kind}</dd></div>
                    <div><dt>GUID do volume</dt><dd className="mono tiny">{v.guid}</dd></div>
                    <div><dt>Capacidade</dt><dd>{formatBytes(v.total, 0)}</dd></div>
                    <div><dt>Usado</dt><dd>{formatBytes(used, 1)}</dd></div>
                    <div><dt>Livre</dt><dd>{formatBytes(v.free, 1)}</dd></div>
                    <div><dt>Última varredura</dt><dd>{formatDate(v.scannedAt)}</dd></div>
                    <div><dt>Raiz protegida</dt><dd>Sim — raiz de volume nunca entra em plano</dd></div>
                  </dl>
                  <Alert tone="info" icon="lock">
                    <b>Raízes de volume são pastas protegidas.</b>
                    <p>
                      Planos só atuam dentro de pastas específicas. Windows, Program Files, perfil do
                      usuário e a pasta do próprio DiskMind também ficam de fora.
                    </p>
                  </Alert>
                </div>
              );
            })()}
          </div>
        </Card>

        <Card>
          <CardHead title="Como a varredura usa o disco" sub="Configuração por tipo de unidade" icon="cpu" />
          <div className="card__body" style={{ display: "grid", gap: 12 }}>
            {[
              {
                t: "SSD interno",
                d: "8 threads, fila limitada, um único gravador no banco",
                icon: "zap" as IconName,
                tone: "ok" as const,
              },
              {
                t: "HD ou disco externo",
                d: "1 thread e prioridade baixa no disco — a máquina continua usável",
                icon: "hard-drive" as IconName,
                tone: "primary" as const,
              },
              {
                t: "Pastas sem permissão",
                d: "Registradas como erro e puladas; nunca interrompem a varredura",
                icon: "ban" as IconName,
                tone: "warn" as const,
              },
              {
                t: "Links e junções",
                d: "Registrados, mas não seguidos — evita loop e contagem dupla",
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
