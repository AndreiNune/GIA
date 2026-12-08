import { Card, CardHead, Stat, Bar, Ring, Alert, Empty } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { useStore } from "../lib/store";
import { useAppearance } from "../lib/appearance";
import { categoriasComCor } from "../lib/categorias";
import { activityFeed, scanJobs, volumes } from "../data/mock";
import { formatBytes, formatDate, formatNumber } from "../lib/format";
import { Thumb } from "../components/FileTable";

/** Textos de atividade em linguagem de uso (sem termos internos). */
const ATIVIDADE: Record<string, string> = {
  scan: "Buscando arquivos novos em C:",
  plan: "Uma organização está esperando você",
  exec: "Uma organização foi concluída",
  priv: "Acesso extra liberado para você",
  agent: "O assistente sugeriu uma limpeza",
};

export function Visao() {
  const { go, plans, collection, openPreview } = useStore();
  const { categoryColors } = useAppearance();
  const pending = plans.filter((p) => p.status === "aguardando");
  const c = volumes[0];
  const used = c.total - c.free;
  const cats = categoriasComCor(categoryColors).sort((a, b) => b.size - a.size);
  const top = cats.slice(0, 6);
  const maxCat = top[0]?.size ?? 1;
  const recent = [...collection]
    .filter((f) => !f.protectedPath)
    .sort((a, b) => +new Date(b.modified) - +new Date(a.modified))
    .slice(0, 4);

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Visão geral</p>
          <h1 className="page-title">O que está ocupando o seu computador</h1>
          <p className="page-sub">
            Um retrato dos seus arquivos agora. Daqui você pode abrir qualquer arquivo para ver o
            conteúdo e decidir com calma o que manter.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--quiet" onClick={() => go("arquivos")}>
            <Icon name="folder-tree" size={14} /> Ver arquivos
          </button>
          <button className="btn btn--primary" onClick={() => go("espacos")}>
            <Icon name="scan" size={14} /> Procurar arquivos
          </button>
        </div>
      </div>

      {pending.length > 0 && (
        <Alert tone="warn" icon="plan">
          <b>Uma organização esperando você.</b> “{pending[0].name}” libera{" "}
          {formatBytes(pending[0].freedOrMoved)} em {pending[0].items.length} arquivos.{" "}
          <button className="btn btn--sm btn--primary" style={{ marginLeft: 8 }} onClick={() => go("organizar")}>
            Ver o que vai sair
          </button>
          <p>Nada é apagado sem a sua confirmação.</p>
        </Alert>
      )}

      <div className="grid grid--kpi">
        <Stat
          label="Espaço em uso"
          bytes={used}
          icon="database"
          tone="primary"
          foot={
            <>
              <span>{Math.round((used / c.total) * 100)}% de {c.id}</span>
              <span className="faint">·</span>
              <span>{formatBytes(c.free)} livres</span>
            </>
          }
        />
        <Stat
          label="Arquivos encontrados"
          value={formatNumber(617_402)}
          icon="layers"
          foot={
            <>
              <span>3 espaços</span>
              <span className="faint">·</span>
              <span>última busca há 4 min</span>
            </>
          }
        />
        <Stat
          label="Pode sair"
          bytes={1_101_460_000}
          icon="trash"
          tone="warn"
          foot={
            <>
              <span>2.903 arquivos sugeridos</span>
              <span className="faint">·</span>
              <span>sempre com motivo</span>
            </>
          }
        />
        <Stat
          label="Cópias repetidas"
          bytes={14_402_000_000}
          icon="copy"
          tone="ok"
          foot={<><span>812 arquivos</span><span className="faint">·</span><span>iguais em conteúdo</span></>}
        />
      </div>

      <div className="grid grid--sidebar">
        <div className="stack" style={{ gap: "var(--sp-5)" }}>
          <Card>
            <CardHead
              title="Ocupação por assunto"
              sub="As cores são as que você escolheu em Aparência"
              icon="pie"
              actions={
                <button className="btn btn--sm btn--ghost" onClick={() => go("assuntos")}>
                  Ver assuntos <Icon name="chevron-right" size={13} />
                </button>
              }
            />
            <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)" }}>
              <div className="stacked-bar" aria-label="Distribuição por assunto">
                {top.map((cat) => (
                  <span
                    key={cat.id}
                    style={{
                      flexBasis: `${(cat.size / top.reduce((s, x) => s + x.size, 0)) * 100}%`,
                      background: cat.color,
                    }}
                    title={`${cat.name} · ${formatBytes(cat.size)}`}
                  />
                ))}
              </div>
              <div className="stack" style={{ gap: 10 }}>
                {top.map((cat) => (
                  <button
                    key={cat.id}
                    className="row-gap"
                    onClick={() => go("assuntos")}
                    style={{ justifyContent: "space-between", padding: "2px 0", width: "100%", textAlign: "left" }}
                  >
                    <span className="row-gap" style={{ gap: 9, minWidth: 0 }}>
                      <span
                        style={{
                          width: 22,
                          height: 22,
                          borderRadius: 6,
                          background: `${cat.color}22`,
                          color: cat.color,
                          display: "grid",
                          placeItems: "center",
                          flex: "none",
                        }}
                      >
                        <Icon name={cat.icon as IconName} size={12} />
                      </span>
                      <span className="small" style={{ color: "var(--text-soft)", fontWeight: 550 }}>
                        {cat.name}
                      </span>
                      <span className="tiny faint">{formatNumber(cat.count)}</span>
                    </span>
                    <span className="row-gap" style={{ gap: 10, flex: "none" }}>
                      <span style={{ width: 110 }}>
                        <Bar value={cat.size / maxCat} color={cat.color} />
                      </span>
                      <span className="small mono" style={{ color: "var(--text)", minWidth: 72, textAlign: "right" }}>
                        {formatBytes(cat.size, 1)}
                      </span>
                    </span>
                  </button>
                ))}
              </div>
            </div>
          </Card>

          <Card>
            <CardHead
              title="Vistos há pouco"
              sub="Toque na miniatura para ver o conteúdo"
              icon="clock"
              actions={
                <button className="btn btn--sm btn--ghost" onClick={() => go("arquivos")}>
                  Ver todos <Icon name="chevron-right" size={13} />
                </button>
              }
            />
            <div className="list">
              {recent.map((f) => (
                <button key={f.id} className="list__row" onClick={() => openPreview(f)}>
                  <Thumb file={f} size={34} onOpen={() => openPreview(f)} />
                  <div className="list__main">
                    <b>{f.name}</b>
                    <small>{f.path}</small>
                  </div>
                  <div className="list__meta">
                    <span className="small mono muted">{formatBytes(f.size)}</span>
                    <span className="badge badge--neutral">{formatDate(f.modified, false)}</span>
                    <Icon name="chevron-right" size={14} className="faint" />
                  </div>
                </button>
              ))}
            </div>
          </Card>

          <Card>
            <CardHead title="Buscas em andamento" sub="Pode usar o computador normalmente" icon="scan" />
            <div className="list">
              {scanJobs.map((j) => (
                <div key={j.id} className="list__row" style={{ cursor: "default" }}>
                  <span
                    className="list__icon"
                    style={{
                      background:
                        j.state === "executando"
                          ? "var(--primary-soft)"
                          : j.state === "pausada"
                            ? "var(--warn-soft)"
                            : "var(--ok-soft)",
                      color:
                        j.state === "executando"
                          ? "var(--primary)"
                          : j.state === "pausada"
                            ? "var(--warn)"
                            : "var(--ok)",
                    }}
                  >
                    <Icon
                      name={j.state === "pausada" ? "pause" : j.state === "concluída" ? "check" : "loader"}
                      size={15}
                    />
                  </span>
                  <div className="list__main" style={{ gap: 6 }}>
                    <div className="row-gap" style={{ justifyContent: "space-between" }}>
                      <b>
                        {j.label
                          .replace("Varredura incremental", "Busca de novidades")
                          .replace("Varredura completa", "Busca completa")
                          .replace("Cálculo de duplicatas (hash parcial)", "Encontrando cópias repetidas")
                          .replace(/\bh?ash\b/gi, "conteúdo")}
                      </b>
                      <span className="tiny faint">
                        {j.state === "executando" ? "acontecendo agora" : j.state === "pausada" ? "pausada" : "concluída"}
                      </span>
                    </div>
                    <Bar
                      value={j.progress}
                      tone={j.state === "pausada" ? "warn" : j.state === "concluída" ? "ok" : undefined}
                    />
                    <small>{j.detail.replace(/\d+ threads?/, "").replace(/·\s*$/, "")}</small>
                  </div>
                  <div className="list__meta">
                    <button className="btn btn--sm btn--quiet" aria-label={j.state === "executando" ? "Pausar" : "Continuar"}>
                      <Icon name={j.state === "executando" ? "pause" : "play"} size={13} />
                    </button>
                  </div>
                </div>
              ))}
            </div>
          </Card>
        </div>

        <div className="stack" style={{ gap: "var(--sp-5)" }}>
          <Card>
            <CardHead title={c.id} sub={c.label} icon="hard-drive" />
            <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)", justifyItems: "center" }}>
              <Ring value={used / c.total} label="em uso" display={`${Math.round((used / c.total) * 100)}%`} />
              <div className="stack" style={{ width: "100%", gap: 6 }}>
                <div className="mini-disk__row"><span>Usado</span><strong>{formatBytes(used, 1)}</strong></div>
                <div className="mini-disk__row"><span>Livre</span><strong>{formatBytes(c.free, 1)}</strong></div>
                <div className="mini-disk__row"><span>Capacidade</span><strong>{formatBytes(c.total, 0)}</strong></div>
                <div className="mini-disk__row"><span>Tipo</span><span>SSD interno</span></div>
              </div>
              <button className="btn btn--quiet" style={{ width: "100%" }} onClick={() => go("espacos")}>
                <Icon name="drive" size={14} /> Ver todos os espaços
              </button>
            </div>
          </Card>

          <Card>
            <CardHead title="Acontecendo" icon="history" />
            <div className="card__body card__body--tight">
              <div className="stack" style={{ gap: 12 }}>
                {activityFeed.map((a, i) => (
                  <div key={i} className="row-gap" style={{ alignItems: "flex-start", gap: 10 }}>
                    <span
                      style={{
                        width: 6,
                        height: 6,
                        borderRadius: 999,
                        background:
                          a.kind === "plan"
                            ? "var(--warn)"
                            : a.kind === "agent"
                              ? "var(--info)"
                              : a.kind === "priv"
                                ? "var(--primary)"
                                : "var(--ok)",
                        marginTop: 6,
                        flex: "none",
                      }}
                    />
                    <div style={{ minWidth: 0 }}>
                      <div className="small" style={{ color: "var(--text-soft)" }}>
                        {ATIVIDADE[a.kind] ?? a.text}
                      </div>
                      <div className="tiny faint">
                        {a.detail
                          .replace(/MFT/g, "lista do disco")
                          .replace(/BLAKE3/g, "conteúdo")
                          .replace(/helper|daemon/g, "DiskMind")
                          .replace(/\s{2,}/g, " ")
                          .trim()}
                      </div>
                    </div>
                    <span className="tiny faint nowrap right">{a.at}</span>
                  </div>
                ))}
              </div>
            </div>
          </Card>

          <Card>
            <CardHead title="O que estes números significam" icon="help" />
            <div className="card__body" style={{ display: "grid", gap: 9 }}>
              {[
                ["Tamanhos", "Confirmados na busca"],
                ["Último uso", "Uma estimativa"],
                ["Quem está usando", "Pode estar incompleto"],
                ["Cópias repetidas", "Confirmado pelo conteúdo"],
              ].map(([t, d]) => (
                <div key={t} className="row-gap" style={{ justifyContent: "space-between", gap: 8 }}>
                  <div>
                    <div className="small" style={{ fontWeight: 600 }}>{t}</div>
                    <div className="tiny faint">{d}</div>
                  </div>
                  <span
                    className={`badge ${
                      d.startsWith("Confirmad") ? "badge--ok" : "badge--warn"
                    }`}
                  >
                    {d.startsWith("Confirmad") ? "Confirmado" : "Estimado"}
                  </span>
                </div>
              ))}
            </div>
          </Card>

          {recent.length === 0 && (
            <Empty title="Nada encontrado ainda" hint="Comece uma busca em Meus espaços para ver seus arquivos aqui." />
          )}
        </div>
      </div>
    </div>
  );
}
