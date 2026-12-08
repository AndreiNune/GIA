import { useMemo, useState } from "react";
import { Card, CardHead, Alert } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { GUIDE_TOPICS } from "../data/guide";
import { MODULES } from "../data/modules";

export function Ajuda() {
  const { go, guideTopic, setGuideTopic } = useStore();
  const [query, setQuery] = useState("");

  const topics = useMemo(() => {
    const q = query.trim().toLowerCase();
    if (!q) return GUIDE_TOPICS;
    return GUIDE_TOPICS.filter(
      (t) =>
        t.title.toLowerCase().includes(q) ||
        t.summary.toLowerCase().includes(q) ||
        t.steps.some((s) => s.text.toLowerCase().includes(q)),
    );
  }, [query]);

  const active =
    GUIDE_TOPICS.find((t) => t.id === guideTopic) ?? topics[0] ?? GUIDE_TOPICS[0];

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Como usar</p>
          <h1 className="page-title">O que você pode fazer aqui</h1>
          <p className="page-sub">
            Um passo a passo de cada parte do Guilume, em linguagem simples. Escolha um assunto à
            esquerda — ou comece pelo primeiro, se for a sua primeira vez.
          </p>
        </div>
        <div className="page-head__actions">
          <div className="search" style={{ width: 250 }}>
            <span className="search__icon">
              <Icon name="search" size={14} />
            </span>
            <input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="O que você quer fazer?"
              aria-label="Procurar nas instruções"
            />
          </div>
        </div>
      </div>

      <div className="guide-hero">
        {[
          {
            icon: "drive" as const,
            title: "Conhecer seus arquivos",
            desc: "Veja o que ocupa espaço e do que cada pasta é feita.",
            to: "espacos" as const,
            label: "Abrir Meus espaços",
          },
          {
            icon: "trash" as const,
            title: "Liberar espaço sem medo",
            desc: "Sugestões com motivo, prévia e confirmação sua.",
            to: "limpeza" as const,
            label: "Ver sugestões",
          },
          {
            icon: "palette" as const,
            title: "Deixar do seu jeito",
            desc: "Cores, texto e cores dos seus assuntos.",
            to: "aparencia" as const,
            label: "Abrir Aparência",
          },
        ].map((c) => (
          <button
            key={c.title}
            className="guide-card"
            onClick={() => go(c.to)}
          >
            <span className="guide-card__icon">
              <Icon name={c.icon} size={17} />
            </span>
            <b>{c.title}</b>
            <span>{c.desc}</span>
            <span className="row-gap" style={{ gap: 4, color: "var(--primary)", fontWeight: 600 }}>
              {c.label} <Icon name="arrow-right" size={12} />
            </span>
          </button>
        ))}
      </div>

      <div className="guide-layout">
        <aside>
          <div className="guide-list">
            <div className="nav-group__label" style={{ paddingLeft: 10 }}>
              Passo a passo
            </div>
            {topics.map((t) => (
              <button
                key={t.id}
                aria-current={active?.id === t.id}
                onClick={() => setGuideTopic(t.id)}
              >
                <Icon name={t.icon} size={15} />
                <span style={{ flex: 1, minWidth: 0, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                  {t.title}
                </span>
                <Icon name="chevron-right" size={12} className="faint" />
              </button>
            ))}
            {topics.length === 0 && (
              <p className="small muted" style={{ padding: "8px 10px" }}>
                Nada encontrado. Tente outra palavra.
              </p>
            )}
          </div>
        </aside>

        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          {active && (
            <>
              <Card>
                <CardHead
                  title={active.title}
                  sub={active.summary}
                  icon={active.icon}
                  actions={
                    <button className="btn btn--sm btn--primary" onClick={() => go(active.module)}>
                      Ir para {MODULES.find((m) => m.id === active.module)?.label}
                      <Icon name="arrow-right" size={12} />
                    </button>
                  }
                />
                <div className="card__body">
                  {active.steps.map((step, i) => (
                    <div className="guide-step" key={i}>
                      <span className="guide-step__n">{i + 1}</span>
                      <div className="guide-step__text">
                        <span>{step.text}</span>
                        {step.to && (
                          <button
                            className="btn btn--sm btn--ghost"
                            style={{ alignSelf: "flex-start", height: 22 }}
                            onClick={() => go(step.to!)}
                          >
                            Abrir {MODULES.find((m) => m.id === step.to)?.label}
                            <Icon name="chevron-right" size={11} />
                          </button>
                        )}
                      </div>
                    </div>
                  ))}
                </div>
              </Card>

              {active.tip && (
                <Alert tone="ok" icon="sparkles">
                  <b>Dica</b>
                  <p>{active.tip}</p>
                </Alert>
              )}
              {active.warning && (
                <Alert tone="warn" icon="shield">
                  <b>Importante</b>
                  <p>{active.warning}</p>
                </Alert>
              )}
            </>
          )}

          <Card>
            <CardHead title="Atalhos que ajudam" icon="zap" />
            <div className="card__body">
              <div className="grid grid--2" style={{ gap: "var(--sp-3)" }}>
                {[
                  ["Ctrl K", "Procurar um arquivo em qualquer tela"],
                  ["Esc", "Fechar a prévia ou uma janela aberta"],
                  ["Clique na miniatura", "Ver o conteúdo antes de decidir"],
                  ["Botão de sol/lua", "Trocar entre modo claro e escuro"],
                  ["Ícone de paleta", "Abrir a Aparência de qualquer tela"],
                ].map(([k, d]) => (
                  <div key={k} className="row-gap" style={{ gap: 10, alignItems: "flex-start" }}>
                    <span className="kbd" style={{ whiteSpace: "nowrap" }}>{k}</span>
                    <span className="small" style={{ color: "var(--text-soft)" }}>{d}</span>
                  </div>
                ))}
              </div>
            </div>
          </Card>

          <Alert tone="info" icon="shield">
            <b>A regra que nunca muda</b>
            <p>
              O Guilume só move ou apaga algo depois de mostrar um plano e receber a sua confirmação.
              Não existe atalho, nem para quem usa o assistente.
            </p>
          </Alert>
        </div>
      </div>
    </div>
  );
}
