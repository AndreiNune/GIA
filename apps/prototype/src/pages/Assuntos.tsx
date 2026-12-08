import { useState } from "react";
import { Card, CardHead, Bar, Switch, Alert } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { useStore } from "../lib/store";
import { useAppearance } from "../lib/appearance";
import { categoriasComCor } from "../lib/categorias";
import { files, rules } from "../data/mock";
import { formatBytes, formatNumber } from "../lib/format";
import { Thumb } from "../components/FileTable";
import { CATEGORY_ICONS } from "../lib/appearance";
import { ICON_LABELS } from "../data/modules";

type Criar = { nome: string; cor: string; icone: string; regra: "tipo" | "pasta" | "palavra"; valor: string };

const TIPOS = ["Fotos", "Documentos", "Vídeos", "Músicas", "Jogos", "Planilhas", "Compactados", "Programas"];

export function Assuntos() {
  const { openPreview, toast, activeCategory, setActiveCategory } = useStore();
  const { categoryColors, setCategoryColor, setCategoryIcon } = useAppearance();
  const [creating, setCreating] = useState(false);
  const [draft, setDraft] = useState<Criar>({
    nome: "",
    cor: "#1e90e3",
    icone: "folder",
    regra: "tipo",
    valor: "Fotos",
  });
  const [ruleState, setRuleState] = useState<Record<string, boolean>>(() =>
    Object.fromEntries(rules.map((r) => [r.id, r.enabled])),
  );

  const lista = categoriasComCor(categoryColors);
  const active = lista.find((c) => c.id === activeCategory) ?? lista[0];
  const inCat = files.filter((f) => f.category === active.id);
  const total = lista.reduce((s, c) => s + c.size, 0);

  const criar = () => {
    if (!draft.nome.trim()) {
      toast({ tone: "warn", title: "Dê um nome ao assunto", body: "Por exemplo: “Faculdade” ou “Viagens”." });
      return;
    }
    setCreating(false);
    toast({
      tone: "ok",
      title: `Assunto “${draft.nome}” criado`,
      body: "Os arquivos que combinarem aparecem nele. Você pode mudar a cor a qualquer momento.",
    });
    setDraft({ nome: "", cor: "#1e90e3", icone: "folder", regra: "tipo", valor: "Fotos" });
  };

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Assuntos</p>
          <h1 className="page-title">Seus arquivos, agrupados por assunto</h1>
          <p className="page-sub">
            Crie assuntos como Jogos, Fotos ou Trabalho e escolha a cor de cada um. A cor acompanha o
            assunto por toda a aplicação — e mudar de cor nunca mexe nos seus arquivos.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--primary" onClick={() => setCreating(true)}>
            <Icon name="plus" size={14} /> Novo assunto
          </button>
        </div>
      </div>

      <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(180px, 1fr))" }}>
        {lista.map((c) => {
          const on = active.id === c.id;
          return (
            <button
              key={c.id}
              className="card"
              onClick={() => setActiveCategory(c.id)}
              style={{
                padding: "var(--sp-3) var(--sp-4)",
                textAlign: "left",
                display: "grid",
                gap: 8,
                borderColor: on ? c.color : undefined,
                boxShadow: on ? "var(--shadow-md)" : undefined,
              }}
            >
              <div className="row-gap" style={{ justifyContent: "space-between" }}>
                <span className="row-gap" style={{ gap: 8, minWidth: 0 }}>
                  <span
                    style={{
                      width: 24,
                      height: 24,
                      borderRadius: 7,
                      display: "grid",
                      placeItems: "center",
                      background: `${c.color}22`,
                      color: c.color,
                      flex: "none",
                    }}
                  >
                    <Icon name={c.icon as IconName} size={14} />
                  </span>
                  <b className="small" style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                    {c.name}
                  </b>
                </span>
                <span className="tiny faint mono">{Math.round((c.size / total) * 100)}%</span>
              </div>
              <div className="small mono" style={{ color: "var(--text)" }}>
                {formatBytes(c.size, 1)}
              </div>
              <Bar value={c.size / lista[0].size} color={c.color} />
              <span className="tiny faint">{formatNumber(c.count)} arquivos</span>
            </button>
          );
        })}
      </div>

      <div className="grid grid--sidebar">
        <Card>
          <CardHead
            title={`Arquivos em ${active.name}`}
            sub={`${formatNumber(active.count)} arquivos · ${formatBytes(active.size)}`}
            icon={active.icon as IconName}
            actions={
              <button className="btn btn--sm btn--ghost" onClick={() => toast({ tone: "info", title: "Mostrando em Arquivos", body: "Filtro por assunto aplicado." })}>
                Abrir em Arquivos <Icon name="chevron-right" size={12} />
              </button>
            }
          />
          <div className="list">
            {inCat.length === 0 ? (
              <div className="empty">
                <b>Ainda não há arquivos de exemplo neste assunto</b>
                <span className="small">A lista completa aparece depois da sua primeira busca.</span>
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
            <CardHead title="Aparência deste assunto" sub="Só para você; os arquivos não mudam" icon="palette" />
            <div className="card__body" style={{ display: "grid", gap: 12 }}>
              <div className="row-gap" style={{ gap: 8 }}>
                <span className="small muted" style={{ width: 44 }}>Cor</span>
                <input
                  type="color"
                  value={active.color}
                  onChange={(e) => setCategoryColor(active.id, e.target.value)}
                  aria-label={`Cor de ${active.name}`}
                  style={{
                    width: 40,
                    height: 28,
                    border: "1px solid var(--border-strong)",
                    borderRadius: 6,
                    background: "none",
                    padding: 2,
                    cursor: "pointer",
                  }}
                />
                <span className="mono tiny faint">{active.color.toUpperCase()}</span>
              </div>
              <div className="row-gap" style={{ gap: 8 }}>
                <span className="small muted" style={{ width: 44 }}>Ícone</span>
                <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(32px, 1fr))", gap: 4, flex: 1 }}>
                  {CATEGORY_ICONS.slice(0, 12).map((ic) => (
                    <button
                      key={ic}
                      className="btn btn--sm"
                      aria-pressed={active.icon === ic}
                      onClick={() => setCategoryIcon(active.id, ic)}
                      title={ICON_LABELS[ic] ?? ic}
                      style={{
                        height: 30,
                        justifyContent: "center",
                        background: active.icon === ic ? "var(--primary-soft)" : undefined,
                        borderColor: active.icon === ic ? "var(--primary-border)" : undefined,
                        color: active.icon === ic ? "var(--primary)" : undefined,
                      }}
                    >
                      <Icon name={ic as IconName} size={14} />
                    </button>
                  ))}
                </div>
              </div>
            </div>
          </Card>

          <Alert tone="info" icon="sparkles">
            <b>Como os arquivos entram em um assunto</b>
            <p>
              Pelo tipo do arquivo, pela pasta onde ele está ou por uma palavra no nome. Você pode ter
              quantas regras quiser no mesmo assunto.
            </p>
          </Alert>
        </div>
      </div>

      <Card>
        <CardHead
          title="O que entra em cada assunto"
          sub="Suas escolhas vêm primeiro; as sugestões do DiskMind só ajudam"
          icon="sliders"
          actions={
            <button className="btn btn--sm btn--quiet" onClick={() => setCreating(true)}>
              <Icon name="plus" size={13} /> Adicionar
            </button>
          }
        />
        <div className="table-wrap">
          <table className="table">
            <thead>
              <tr>
                <th>Regra</th>
                <th>Como reconhece</th>
                <th>Quem criou</th>
                <th className="is-num">Arquivos</th>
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
                      <span style={{ color: "var(--text)" }}>
                        {r.label
                          .replace("extensão + caminho", "tipo e pasta")
                          .replace("caminho + tamanho", "pasta e tamanho")
                          .replace("nome + caminho", "nome e pasta")
                          .replace("caminho + app dono", "pasta e programa")
                          .replace("conteúdo do nome", "palavra no nome")}
                      </span>
                    </div>
                  </td>
                  <td>
                    <span className="badge badge--neutral">
                      {r.kind === "extensão + caminho"
                        ? "tipo e pasta"
                        : r.kind === "caminho + tamanho"
                          ? "pasta e tamanho"
                          : r.kind === "nome + caminho"
                            ? "nome e pasta"
                            : r.kind === "caminho + app dono"
                              ? "pasta e programa"
                              : "palavra no nome"}
                    </span>
                  </td>
                  <td>
                    <span
                      className={`badge ${
                        r.origin === "usuário" ? "badge--primary" : r.origin === "automática" ? "badge--ok" : "badge--warn"
                      }`}
                    >
                      {r.origin === "usuário" ? "você" : r.origin === "automática" ? "DiskMind" : "sugestão"}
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
                          title: v ? "Regra ligada" : "Regra desligada",
                          body: "Nada é movido no disco por causa disso.",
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

      {creating && (
        <div className="modal-backdrop" onClick={() => setCreating(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()} role="dialog" aria-modal="true">
            <div className="modal__head">
              <span className="modal__icon" style={{ background: "var(--primary-soft)", color: "var(--primary)" }}>
                <Icon name="tags" size={19} />
              </span>
              <div>
                <h2>Novo assunto</h2>
                <p>Dê um nome, escolha a cor e diga o que entra nele.</p>
              </div>
            </div>
            <div className="modal__body">
              <div className="field">
                <label className="field__label" htmlFor="assunto-nome">Nome do assunto</label>
                <input
                  id="assunto-nome"
                  className="input"
                  autoFocus
                  value={draft.nome}
                  onChange={(e) => setDraft({ ...draft, nome: e.target.value })}
                  placeholder="Faculdade, Viagens, Trabalho…"
                />
              </div>

              <div className="field">
                <span className="field__label">Cor e ícone</span>
                <div className="row-gap" style={{ gap: 8 }}>
                  <input
                    type="color"
                    value={draft.cor}
                    onChange={(e) => setDraft({ ...draft, cor: e.target.value })}
                    aria-label="Cor do assunto"
                    style={{
                      width: 44,
                      height: 32,
                      border: "1px solid var(--border-strong)",
                      borderRadius: 7,
                      background: "none",
                      padding: 2,
                      cursor: "pointer",
                    }}
                  />
                  <div style={{ display: "flex", gap: 4, flexWrap: "wrap" }}>
                    {CATEGORY_ICONS.slice(0, 10).map((ic) => (
                      <button
                        key={ic}
                        className="btn btn--sm"
                        aria-pressed={draft.icone === ic}
                        onClick={() => setDraft({ ...draft, icone: ic })}
                        title={ICON_LABELS[ic] ?? ic}
                        style={{
                          width: 30,
                          height: 30,
                          justifyContent: "center",
                          background: draft.icone === ic ? "var(--primary-soft)" : undefined,
                          color: draft.icone === ic ? "var(--primary)" : undefined,
                          borderColor: draft.icone === ic ? "var(--primary-border)" : undefined,
                        }}
                      >
                        <Icon name={ic as IconName} size={14} />
                      </button>
                    ))}
                  </div>
                </div>
              </div>

              <div className="field">
                <span className="field__label">O que entra neste assunto</span>
                <div className="row-gap" style={{ gap: 6 }}>
                  {(
                    [
                      ["tipo", "Pelo tipo do arquivo"],
                      ["pasta", "Pela pasta onde está"],
                      ["palavra", "Por uma palavra no nome"],
                    ] as const
                  ).map(([key, label]) => (
                    <button
                      key={key}
                      className="chip"
                      aria-pressed={draft.regra === key}
                      onClick={() => setDraft({ ...draft, regra: key })}
                    >
                      {label}
                    </button>
                  ))}
                </div>
                {draft.regra === "tipo" ? (
                  <select
                    className="select"
                    value={draft.valor}
                    onChange={(e) => setDraft({ ...draft, valor: e.target.value })}
                  >
                    {TIPOS.map((t) => (
                      <option key={t}>{t}</option>
                    ))}
                  </select>
                ) : (
                  <input
                    className="input"
                    value={draft.valor}
                    onChange={(e) => setDraft({ ...draft, valor: e.target.value })}
                    placeholder={draft.regra === "pasta" ? "C:\\Users\\andre\\Faculdade" : "prova, trabalho, receita…"}
                  />
                )}
                <span className="field__hint">
                  Você pode adicionar mais regras depois. Nada é movido no disco por causa de um assunto.
                </span>
              </div>
            </div>
            <div className="modal__foot">
              <button className="btn btn--ghost" onClick={() => setCreating(false)}>
                Cancelar
              </button>
              <button className="btn btn--primary" onClick={criar}>
                Criar assunto
              </button>
            </div>
          </div>
        </div>
      )}

    </div>
  );
}
