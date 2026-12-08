import { Card, CardHead, Stat, Bar, Ring, Alert, TrustPill, Empty } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { activityFeed, categories, scanJobs, volumes, trustNotes } from "../data/mock";
import { formatBytes, formatDate, formatNumber } from "../lib/format";
import { Thumb } from "../components/FileTable";

export function Painel() {
  const { go, plans, collection, openPreview } = useStore();
  const pending = plans.filter((p) => p.status === "aguardando");
  const c = volumes[0];
  const used = c.total - c.free;
  const maxCat = Math.max(...categories.map((x) => x.size));
  const topCategories = [...categories].sort((a, b) => b.size - a.size).slice(0, 6);
  const recent = [...collection]
    .filter((f) => !f.protectedPath)
    .sort((a, b) => +new Date(b.modified) - +new Date(a.modified))
    .slice(0, 4);

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Painel</p>
          <h1 className="page-title">O que está ocupando seu disco</h1>
          <p className="page-sub">
            Inventário de C:, B: e do pendrive. Nada aqui altera arquivos: esta tela só mostra o que
            a varredura encontrou e aponta o que pode ser descartável, com o motivo de cada sugestão.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--quiet" onClick={() => go("explorador")}>
            <Icon name="folder-tree" size={14} /> Explorar arquivos
          </button>
          <button className="btn btn--primary" onClick={() => go("volumes")}>
            <Icon name="scan" size={14} /> Nova varredura
          </button>
        </div>
      </div>

      {pending.length > 0 && (
        <Alert tone="warn" icon="plan">
          <b>{pending.length} plano aguardando sua confirmação.</b>{" "}
          “{pending[0].name}” libera {formatBytes(pending[0].freedOrMoved)} em{" "}
          {pending[0].items.length} itens.{" "}
          <button
            className="btn btn--sm btn--primary"
            style={{ marginLeft: 8 }}
            onClick={() => go("planos")}
          >
            Ver prévia do plano
          </button>
          <p>Sem a sua confirmação, nada é apagado ou movido.</p>
        </Alert>
      )}

      <div className="grid grid--kpi">
        <Stat
          label="Espaço em uso (C:)"
          bytes={used}
          icon="database"
          tone="primary"
          foot={
            <>
              <span>{Math.round((used / c.total) * 100)}% do volume</span>
              <span className="faint">·</span>
              <span>{formatBytes(c.free)} livres</span>
            </>
          }
        />
        <Stat
          label="Itens inventariados"
          value={formatNumber(617_402)}
          icon="layers"
          foot={<><span>3 volumes</span><span className="faint">·</span><span>12,4 min na última varredura</span></>}
        />
        <Stat
          label="Provável descarte"
          bytes={1_101_460_000}
          icon="trash"
          tone="warn"
          foot={<><span>2.903 itens sugeridos</span><span className="faint">·</span><span>sempre com motivo</span></>}
        />
        <Stat
          label="Duplicatas exatas"
          bytes={14_402_000_000}
          icon="copy"
          tone="ok"
          foot={<><span>812 arquivos</span><span className="faint">·</span><span>hash BLAKE3</span></>}
        />
      </div>

      <div className="grid grid--sidebar">
        <div className="stack" style={{ gap: "var(--sp-5)" }}>
          <Card>
            <CardHead
              title="Ocupação por categoria"
              sub="Soma dos tamanhos realmente gravados no disco"
              icon="pie"
              actions={
                <button className="btn btn--sm btn--ghost" onClick={() => go("categorias")}>
                  Ver todas <Icon name="chevron-right" size={13} />
                </button>
              }
            />
            <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)" }}>
              <div className="stacked-bar" aria-label="Distribuição por categoria">
                {topCategories.map((cat) => (
                  <span
                    key={cat.id}
                    style={{
                      flexBasis: `${(cat.size / topCategories.reduce((s, x) => s + x.size, 0)) * 100}%`,
                      background: cat.color,
                    }}
                    title={`${cat.name} · ${formatBytes(cat.size)}`}
                  />
                ))}
              </div>
              <div className="stack" style={{ gap: 10 }}>
                {topCategories.map((cat) => (
                  <button
                    key={cat.id}
                    className="row-gap"
                    onClick={() => go("categorias")}
                    style={{
                      justifyContent: "space-between",
                      padding: "2px 0",
                      textAlign: "left",
                      width: "100%",
                    }}
                  >
                    <span className="row-gap" style={{ gap: 9 }}>
                      <span className="swatch" style={{ background: cat.color, width: 10, height: 10 }} />
                      <span className="small" style={{ color: "var(--text-soft)", fontWeight: 550 }}>
                        {cat.name}
                      </span>
                      <span className="tiny faint">{formatNumber(cat.count)} itens</span>
                    </span>
                    <span className="row-gap" style={{ gap: 10, flex: "none" }}>
                      <span style={{ width: 120 }}>
                        <Bar value={cat.size / maxCat} />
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
              title="Arquivos recentes"
              sub="Clique na miniatura para ver o conteúdo antes de decidir"
              icon="clock"
              actions={
                <button className="btn btn--sm btn--ghost" onClick={() => go("explorador")}>
                  Abrir explorador <Icon name="chevron-right" size={13} />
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
            <CardHead title="Tarefas em andamento" sub="A varredura roda com prioridade baixa e pausa" icon="scan" />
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
                    <Icon name={j.state === "pausada" ? "pause" : j.state === "concluída" ? "check" : "loader"} size={15} />
                  </span>
                  <div className="list__main" style={{ gap: 6 }}>
                    <div className="row-gap" style={{ justifyContent: "space-between" }}>
                      <b>{j.label}</b>
                      <span className="tiny faint">
                        {j.threads} {j.threads === 1 ? "thread" : "threads"}
                      </span>
                    </div>
                    <Bar value={j.progress} tone={j.state === "pausada" ? "warn" : j.state === "concluída" ? "ok" : undefined} />
                    <small>{j.detail}</small>
                  </div>
                  <div className="list__meta">
                    <button className="btn btn--sm btn--quiet" aria-label="Pausar">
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
            <CardHead title="Volume principal" icon="hard-drive" />
            <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)", justifyItems: "center" }}>
              <Ring value={used / c.total} label="em uso" display={`${Math.round((used / c.total) * 100)}%`} />
              <div className="stack" style={{ width: "100%", gap: 6 }}>
                <div className="mini-disk__row">
                  <span>Usado</span>
                  <strong>{formatBytes(used, 1)}</strong>
                </div>
                <div className="mini-disk__row">
                  <span>Livre</span>
                  <strong>{formatBytes(c.free, 1)}</strong>
                </div>
                <div className="mini-disk__row">
                  <span>Capacidade</span>
                  <strong>{formatBytes(c.total, 0)}</strong>
                </div>
                <div className="mini-disk__row">
                  <span>Acesso</span>
                  <span>SSD NVMe · NTFS</span>
                </div>
              </div>
            </div>
          </Card>

          <Card>
            <CardHead title="Confiança dos dados" sub="O selo aparece em cada número" icon="shield" />
            <div className="card__body" style={{ display: "grid", gap: 10 }}>
              {trustNotes.map((t) => (
                <div key={t.label} className="row-gap" style={{ justifyContent: "space-between", gap: 8 }}>
                  <div style={{ minWidth: 0 }}>
                    <div className="small" style={{ fontWeight: 550 }}>
                      {t.label}
                    </div>
                    <div className="tiny faint" style={{ maxWidth: "26ch" }}>
                      {t.why}
                    </div>
                  </div>
                  <TrustPill kind={t.value === "Verificado" ? "verificado" : "estimado"} label={t.value} />
                </div>
              ))}
            </div>
          </Card>

          <Card>
            <CardHead title="Atividade" icon="history" />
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
                        {a.text}
                      </div>
                      <div className="tiny faint">{a.detail}</div>
                    </div>
                    <span className="tiny faint nowrap right">{a.at}</span>
                  </div>
                ))}
              </div>
            </div>
          </Card>

          {recent.length === 0 && <Empty title="Nada inventariado ainda" hint="Inicie uma varredura para ver os arquivos aqui." />}
        </div>
      </div>
    </div>
  );
}
