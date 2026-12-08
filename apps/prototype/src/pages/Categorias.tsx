import { useState } from "react";
import { Card, CardHead, Bar, Switch, Alert } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { categories, files, rules } from "../data/mock";
import { formatBytes, formatNumber } from "../lib/format";
import { Thumb } from "../components/FileTable";

export function Categorias() {
  const { openPreview, toast } = useStore();
  const [active, setActive] = useState(categories[0].id);
  const [ruleState, setRuleState] = useState(() =>
    Object.fromEntries(rules.map((r) => [r.id, r.enabled])),
  );

  const cat = categories.find((c) => c.id === active)!;
  const inCat = files.filter((f) => f.category === cat.id);
  const total = categories.reduce((s, c) => s + c.size, 0);

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Categorias</p>
          <h1 className="page-title">Agrupamento por conteúdo real</h1>
          <p className="page-sub">
            A categoria vem de extensão, conteúdo do arquivo, caminho, app dono e pasta predominante.
            Regras suas vencem as automáticas, e toda sugestão automática continua sendo sugestão.
          </p>
        </div>
        <div className="page-head__actions">
          <button
            className="btn btn--quiet"
            onClick={() =>
              toast({ tone: "info", title: "Recategorização agendada", body: "Só as regras alteradas serão aplicadas." })
            }
          >
            <Icon name="refresh" size={14} /> Recategorizar
          </button>
          <button
            className="btn btn--primary"
            onClick={() => toast({ tone: "ok", title: "Nova regra", body: "Regra criada como rascunho; nada é movido até você confirmar." })}
          >
            <Icon name="plus" size={14} /> Nova regra
          </button>
        </div>
      </div>

      <div className="grid grid--kpi">
        <div className="card stat">
          <div className="stat__label" style={{ color: "var(--primary)" }}>
            <Icon name="tags" size={13} /> Categorias
          </div>
          <div className="stat__value">
            10 <small>ativas</small>
          </div>
          <div className="stat__foot">
            <span>2 automáticas</span>
            <span className="faint">·</span>
            <span>1 sugestão pendente</span>
          </div>
        </div>
        <div className="card stat">
          <div className="stat__label" style={{ color: "var(--ok)" }}>
            <Icon name="check-circle" size={13} /> Classificados
          </div>
          <div className="stat__value">
            99,8 <small>%</small>
          </div>
          <div className="stat__foot">
            <span>1.209 itens sem categoria</span>
          </div>
        </div>
        <div className="card stat">
          <div className="stat__label" style={{ color: "var(--warn)" }}>
            <Icon name="sparkles" size={13} /> Sugestões automáticas
          </div>
          <div className="stat__value">
            3 <small>regras</small>
          </div>
          <div className="stat__foot">
            <span>Nunca aplicadas sozinhas</span>
          </div>
        </div>
      </div>

      <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))" }}>
        {categories.map((c) => (
          <button
            key={c.id}
            className="card"
            onClick={() => setActive(c.id)}
            style={{
              padding: "var(--sp-3) var(--sp-4)",
              textAlign: "left",
              display: "grid",
              gap: 8,
              borderColor: active === c.id ? "var(--primary)" : undefined,
              boxShadow: active === c.id ? "var(--shadow-md)" : undefined,
              cursor: "pointer",
            }}
          >
            <div className="row-gap" style={{ justifyContent: "space-between" }}>
              <span className="row-gap" style={{ gap: 8 }}>
                <span className="swatch" style={{ background: c.color, width: 11, height: 11 }} />
                <b className="small">{c.name}</b>
              </span>
              <span className="tiny faint mono">{Math.round((c.size / total) * 100)}%</span>
            </div>
            <div className="small mono" style={{ color: "var(--text)" }}>
              {formatBytes(c.size, 1)}
            </div>
            <Bar value={c.size / categories[0].size} />
            <span className="tiny faint">{formatNumber(c.count)} itens</span>
          </button>
        ))}
      </div>

      <div className="grid grid--sidebar">
        <Card>
          <CardHead
            title={`Arquivos em ${cat.name}`}
            sub={`${formatNumber(cat.count)} itens · ${formatBytes(cat.size)}`}
            icon="folder-tree"
            actions={
              <button className="btn btn--sm btn--ghost">
                Abrir no explorador <Icon name="chevron-right" size={13} />
              </button>
            }
          />
          <div className="list">
            {inCat.length === 0 ? (
              <div className="empty">
                <b>Sem arquivos de exemplo nesta categoria</b>
                <span className="small">A lista completa vem do banco após a varredura.</span>
              </div>
            ) : (
              inCat.map((f) => (
                <button key={f.id} className="list__row" onClick={() => openPreview(f)}>
                  <Thumb file={f} size={34} onOpen={() => openPreview(f)} />
                  <div className="list__main">
                    <b>{f.name}</b>
                    <small>{f.path}</small>
                  </div>
                  <div className="list__meta">
                    <span className="small mono muted">{formatBytes(f.size)}</span>
                    <Icon name="chevron-right" size={14} className="faint" />
                  </div>
                </button>
              ))
            )}
          </div>
        </Card>

        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          <Card>
            <CardHead title="Como esta categoria é decidida" icon="sparkles" />
            <div className="card__body" style={{ display: "grid", gap: 10 }}>
              {[
                { i: "file-text" as const, t: "Extensão", d: "jpg, png, heic…" },
                { i: "eye" as const, t: "Conteúdo", d: "Assinatura real do arquivo, não só o nome" },
                { i: "folder" as const, t: "Caminho", d: "Pasta predominante do item" },
                { i: "terminal" as const, t: "App dono", d: "Quem usa o arquivo" },
                { i: "user" as const, t: "Suas regras", d: "Vencem todas as automáticas" },
              ].map((r) => (
                <div key={r.t} className="row-gap" style={{ alignItems: "flex-start", gap: 9 }}>
                  <span className="nav-item__icon" style={{ marginTop: 2 }}>
                    <Icon name={r.i} size={13} />
                  </span>
                  <div>
                    <div className="small" style={{ fontWeight: 600 }}>{r.t}</div>
                    <div className="tiny muted">{r.d}</div>
                  </div>
                </div>
              ))}
              <Alert tone="warn">
                <b>Sugestões automáticas sempre ficam como sugestão.</b>
                <p>Você aprova, edita ou ignora. Nada é reorganizado sem plano e confirmação.</p>
              </Alert>
            </div>
          </Card>
        </div>
      </div>

      <Card>
        <CardHead
          title="Regras"
          sub="Suas regras primeiro; as automáticas só sugerem"
          icon="sliders"
          actions={
            <button className="btn btn--sm btn--quiet">
              <Icon name="plus" size={13} /> Adicionar
            </button>
          }
        />
        <div className="table-wrap">
          <table className="table">
            <thead>
              <tr>
                <th>Regra</th>
                <th>Tipo</th>
                <th>Origem</th>
                <th className="is-num">Correspondências</th>
                <th style={{ width: 90 }}>Ativa</th>
              </tr>
            </thead>
            <tbody>
              {rules.map((r) => (
                <tr key={r.id}>
                  <td>
                    <div className="row-gap" style={{ gap: 8 }}>
                      <Icon
                        name={r.origin === "usuário" ? "user" : r.origin === "automática" ? "sparkles" : "help"}
                        size={13}
                        className="faint"
                      />
                      <span style={{ color: "var(--text)" }}>{r.label}</span>
                    </div>
                  </td>
                  <td>
                    <span className="badge badge--neutral">{r.kind}</span>
                  </td>
                  <td>
                    <span
                      className={`badge ${
                        r.origin === "usuário" ? "badge--primary" : r.origin === "automática" ? "badge--ok" : "badge--warn"
                      }`}
                    >
                      {r.origin}
                    </span>
                  </td>
                  <td className="is-num mono">{formatNumber(r.matches)}</td>
                  <td>
                    <Switch
                      checked={ruleState[r.id]}
                      onChange={(v) => {
                        setRuleState((s) => ({ ...s, [r.id]: v }));
                        toast({
                          tone: v ? "ok" : "info",
                          title: `Regra ${v ? "ativada" : "desativada"}`,
                          body: "A mudança não move arquivos sozinha.",
                        });
                      }}
                    />
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </Card>
    </div>
  );
}
