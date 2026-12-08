import { useState } from "react";
import { Card, CardHead, Alert, Stepper, Empty } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { files, type Plan } from "../data/mock";
import { formatBytes, formatDate } from "../lib/format";
import { Thumb } from "../components/FileTable";
import { ConfirmDialog } from "../components/ConfirmDialog";

const statusBadge: Record<Plan["status"], { cls: string; label: string }> = {
  rascunho: { cls: "badge--neutral", label: "Rascunho" },
  aguardando: { cls: "badge--warn", label: "Aguardando confirmação" },
  executado: { cls: "badge--ok", label: "Executado" },
  desfeito: { cls: "badge--neutral", label: "Desfeito" },
  cancelado: { cls: "badge--danger", label: "Cancelado" },
};

const STEPS = ["Criar plano", "Ver prévia", "Confirmar com token", "Executar", "Registrar"];

export function Planos() {
  const { plans, updatePlan, toast, openPreview } = useStore();
  const [activeId, setActiveId] = useState<string>(plans[0]?.id ?? "");
  const [confirming, setConfirming] = useState(false);
  const [secondStep, setSecondStep] = useState(false);
  const [confirmUndo, setConfirmUndo] = useState(false);

  const plan = plans.find((p) => p.id === activeId) ?? plans[0];
  const items = plan?.items.map((i) => ({ item: i, file: files.find((f) => f.id === i.fileId)! })) ?? [];

  const stepIndex =
    plan?.status === "aguardando"
      ? 1
      : plan?.status === "executado"
        ? 4
        : plan?.status === "desfeito"
          ? 4
          : plan?.status === "cancelado"
            ? 1
            : 0;

  const blocked = items.filter((x) => x.file?.protectedPath || x.file?.openNow);

  const execute = () => {
    if (!plan) return;
    updatePlan(plan.id, {
      status: "executado",
      executedAt: new Date().toISOString(),
      confirmedAt: new Date().toISOString(),
      token: `tok_${Math.random().toString(16).slice(2, 6)}…${Math.random().toString(16).slice(2, 6)} · gasto`,
    });
    toast({
      tone: "ok",
      title: "Plano executado",
      body: `${items.length} itens processados. Todo passo ficou no histórico e pode ser desfeito.`,
    });
    setConfirming(false);
    setSecondStep(false);
  };

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Planos e histórico</p>
          <h1 className="page-title">Ver antes, decidir depois</h1>
          <p className="page-sub">
            Fluxo único, sem atalho: criar plano, ver prévia, confirmar com token, executar e
            registrar. Se o plano mudar, o token deixa de valer.
          </p>
        </div>
        <div className="page-head__actions">
          <button
            className="btn btn--quiet"
            onClick={() => toast({ tone: "info", title: "Histórico exportado", body: "CSV com todos os passos e tokens usados." })}
          >
            <Icon name="download" size={14} /> Exportar histórico
          </button>
        </div>
      </div>

      <div className="grid" style={{ gridTemplateColumns: "320px minmax(0, 1fr)" }}>
        {/* --------------------------- lista de planos --------------------------- */}
        <div className="stack" style={{ gap: "var(--sp-3)" }}>
          <Card>
            <CardHead title="Planos" sub={`${plans.length} no histórico`} icon="plan" />
            <div className="list">
              {plans.map((p) => {
                const st = statusBadge[p.status];
                return (
                  <button
                    key={p.id}
                    className="list__row"
                    onClick={() => setActiveId(p.id)}
                    aria-current={p.id === plan?.id ? "page" : undefined}
                    style={
                      p.id === plan?.id
                        ? { background: "var(--active-bg)", boxShadow: "inset 3px 0 0 var(--primary)" }
                        : undefined
                    }
                  >
                    <span
                      className="list__icon"
                      style={{
                        background:
                          p.status === "aguardando"
                            ? "var(--warn-soft)"
                            : p.status === "executado"
                              ? "var(--ok-soft)"
                              : "var(--surface-3)",
                        color:
                          p.status === "aguardando"
                            ? "var(--warn)"
                            : p.status === "executado"
                              ? "var(--ok)"
                              : "var(--text-muted)",
                      }}
                    >
                      <Icon
                        name={
                          p.status === "executado"
                            ? "check"
                            : p.status === "cancelado"
                              ? "x"
                              : p.status === "desfeito"
                                ? "undo"
                                : "plan"
                        }
                        size={15}
                      />
                    </span>
                    <div className="list__main">
                      <b>{p.name}</b>
                      <small>
                        {formatDate(p.createdAt, false)} · {p.items.length} itens · {formatBytes(p.freedOrMoved, 1)}
                      </small>
                    </div>
                    <span className={`badge ${st.cls}`} style={{ fontSize: 9.5 }}>
                      {p.status === "aguardando" ? "pendente" : st.label}
                    </span>
                  </button>
                );
              })}
            </div>
          </Card>

          <Card>
            <CardHead title="Regras do fluxo" icon="shield" />
            <div className="card__body" style={{ display: "grid", gap: 10 }}>
              {[
                "A prévia mostra itens, espaço liberado, volumes, conflitos e avisos",
                "O token vale só para este plano exato",
                "Cada item é reconferido antes de executar",
                "Apagar vai para a Lixeira",
                "Exclusão permanente nunca é oferecida ao agente",
                "Movimentos podem ser desfeitos pelo histórico",
              ].map((t) => (
                <div key={t} className="row-gap" style={{ gap: 8, alignItems: "flex-start" }}>
                  <Icon name="check" size={12} style={{ color: "var(--ok)", flex: "none", marginTop: 4 }} />
                  <span className="tiny" style={{ color: "var(--text-soft)" }}>{t}</span>
                </div>
              ))}
            </div>
          </Card>
        </div>

        {/* ------------------------------ detalhe ------------------------------- */}
        {!plan ? (
          <Card>
            <Empty title="Nenhum plano ainda" hint="Selecione itens no explorador ou nos descartáveis e prepare um plano." />
          </Card>
        ) : (
          <div className="stack" style={{ gap: "var(--sp-4)" }}>
            <Card>
              <CardHead
                title={plan.name}
                sub={`${plan.id} · criado em ${formatDate(plan.createdAt)} · origem: ${
                  plan.origin === "humano" ? "você" : "agente de IA (somente proposta)"
                }`}
                icon="plan"
                actions={<span className={`badge ${statusBadge[plan.status].cls}`}>{statusBadge[plan.status].label}</span>}
              />
              <div className="card__body" style={{ display: "grid", gap: "var(--sp-4)" }}>
                <Stepper steps={STEPS} current={stepIndex} />

                <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(150px, 1fr))", gap: "var(--sp-3)" }}>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Espaço a liberar</div>
                    <div className="stat__value" style={{ fontSize: "var(--fs-xl)" }}>
                      {formatBytes(plan.freedOrMoved, 2)}
                    </div>
                  </div>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Itens</div>
                    <div className="stat__value" style={{ fontSize: "var(--fs-xl)" }}>
                      {plan.items.length}
                    </div>
                  </div>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Volumes afetados</div>
                    <div className="stat__value" style={{ fontSize: "var(--fs-xl)" }}>
                      <span className="mono">{plan.volumes.join(" ")}</span>
                    </div>
                  </div>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Token</div>
                    <div className="small mono" style={{ color: plan.token ? "var(--text)" : "var(--text-faint)" }}>
                      {plan.token ?? "não emitido"}
                    </div>
                  </div>
                </div>

                {plan.status === "aguardando" && blocked.length > 0 && (
                  <Alert tone="warn" icon="alert">
                    <b>{blocked.length} item(ns) serão pulados na execução.</b>
                    <p>{blocked.map((b) => b.file.name).join(" · ")} — protegido ou aberto agora.</p>
                  </Alert>
                )}

                {plan.conflicts.length > 0 && (
                  <Alert tone="warn" icon="copy">
                    <b>Conflito resolvido</b>
                    <p>{plan.conflicts[0]}</p>
                  </Alert>
                )}

                <div>
                  <h3 className="section-title">
                    Itens do plano
                    <span className="section-title__hint">clique na miniatura para conferir o conteúdo</span>
                  </h3>
                  <div className="table-wrap card card--flat" style={{ overflow: "hidden" }}>
                    <table className="table">
                      <thead>
                        <tr>
                          <th style={{ width: 38 }} />
                          <th>Arquivo</th>
                          <th>Ação</th>
                          <th className="is-num">Tamanho</th>
                          <th>Estado</th>
                        </tr>
                      </thead>
                      <tbody>
                        {items.map(({ item, file }) => {
                          const skip = file.protectedPath || file.openNow;
                          return (
                            <tr key={item.fileId}>
                              <td>
                                <Thumb file={file} onOpen={() => openPreview(file)} />
                              </td>
                              <td>
                                <div className="table__file-name">
                                  <b>{file.name}</b>
                                  <small>{file.path}</small>
                                </div>
                              </td>
                              <td>
                                <span className={`badge ${item.action === "apagar" ? "badge--danger" : "badge--primary"}`}>
                                  <Icon name={item.action === "apagar" ? "trash" : "arrow-right"} size={10} />
                                  {item.action === "apagar" ? "Lixeira" : "mover"}
                                </span>
                                {item.target && <div className="tiny faint mono">{item.target}</div>}
                              </td>
                              <td className="is-num mono">{formatBytes(file.size)}</td>
                              <td>
                                {skip ? (
                                  <span className="badge badge--warn">
                                    <Icon name="ban" size={10} /> pulado
                                  </span>
                                ) : plan.status === "executado" ? (
                                  <span className="badge badge--ok">
                                    <Icon name="check" size={10} /> concluído
                                  </span>
                                ) : (
                                  <span className="badge badge--neutral">pronto</span>
                                )}
                              </td>
                            </tr>
                          );
                        })}
                      </tbody>
                    </table>
                  </div>
                </div>

                <div className="row-gap" style={{ justifyContent: "space-between", gap: 12 }}>
                  <div className="tiny faint" style={{ maxWidth: "56ch" }}>
                    {plan.status === "aguardando"
                      ? "Confirmação em duas etapas: o plano acima é a explicação; digitar a palavra e confirmar é a sua autorização."
                      : plan.status === "executado"
                        ? "Execução registrada no histórico. Movimentos podem ser desfeitos enquanto os arquivos existirem."
                        : "Plano encerrado. Nenhuma ação adicional será executada."}
                  </div>
                  <div className="row-gap">
                    {plan.status === "aguardando" && (
                      <>
                        <button
                          className="btn btn--ghost"
                          onClick={() => {
                            updatePlan(plan.id, { status: "cancelado" });
                            toast({ tone: "info", title: "Plano cancelado", body: "Nenhum arquivo foi tocado." });
                          }}
                        >
                          Cancelar plano
                        </button>
                        <button className="btn btn--primary" onClick={() => setConfirming(true)}>
                          <Icon name="key" size={14} /> Confirmar e executar
                        </button>
                      </>
                    )}
                    {plan.status === "executado" && (
                      <button className="btn btn--quiet" onClick={() => setConfirmUndo(true)}>
                        <Icon name="undo" size={14} /> Desfazer movimentos
                      </button>
                    )}
                  </div>
                </div>
              </div>
            </Card>

            <Card>
              <CardHead title="Trilha de auditoria deste plano" sub="Cada passo fica registrado com data, ator e resultado" icon="history" />
              <div className="card__body">
                <ol className="stack" style={{ listStyle: "none", padding: 0, margin: 0, gap: 0 }}>
                  {[
                    { t: "Plano criado", at: plan.createdAt, who: plan.origin === "agente" ? "agente de IA" : "você" },
                    { t: "Prévia revisada", at: plan.createdAt, who: "você" },
                    plan.confirmedAt ? { t: "Confirmado com token", at: plan.confirmedAt, who: "você (humano)" } : null,
                    plan.executedAt ? { t: "Execução concluída", at: plan.executedAt, who: "daemon" } : null,
                    plan.undoneAt ? { t: "Movimentos desfeitos", at: plan.undoneAt, who: "você" } : null,
                  ]
                    .filter(Boolean)
                    .map((e, i, arr) => {
                      const ev = e!;
                      return (
                        <li key={i} style={{ display: "flex", gap: 12, paddingBottom: i === arr.length - 1 ? 0 : 14 }}>
                          <div style={{ display: "grid", justifyItems: "center", gap: 2, flex: "none" }}>
                            <span
                              style={{
                                width: 9,
                                height: 9,
                                borderRadius: 999,
                                background: "var(--primary)",
                                marginTop: 5,
                              }}
                            />
                            {i < arr.length - 1 && <span style={{ width: 1, flex: 1, background: "var(--divider)", minHeight: 18 }} />}
                          </div>
                          <div style={{ flex: 1, minWidth: 0 }}>
                            <div className="small" style={{ fontWeight: 600 }}>{ev.t}</div>
                            <div className="tiny faint">
                              {formatDate(ev.at)} · {ev.who}
                            </div>
                          </div>
                        </li>
                      );
                    })}
                </ol>
              </div>
            </Card>

            {plan.warnings.length > 0 && (
              <Alert tone="info" icon="info">
                <b>Avisos registrados</b>
                <p>{plan.warnings.join(" · ")}</p>
              </Alert>
            )}
          </div>
        )}
      </div>

      {confirming && plan && (
        <>
          {!secondStep ? (
            <ConfirmDialog
              tone="danger"
              icon="key"
              title="Confirmar o plano e executar?"
              subtitle="Esta é a etapa de autorização. O token vale apenas para este plano exato — se algo mudar, ele deixa de valer."
              confirmLabel={plan.secondConfirm ? "Continuar (plano grande)" : "Autorizar execução"}
              confirmWord="CONFIRMAR"
              bullets={[
                `${items.length} itens · ${formatBytes(plan.freedOrMoved)} em ${plan.volumes.join(", ")}`,
                "Itens vão para a Lixeira, não são excluídos permanentemente.",
                "Itens alterados desde a varredura serão pulados.",
                plan.origin === "agente"
                  ? "Atenção: planos propostos pelo agente nunca se confirmam sozinhos."
                  : "A execução pode ser desfeita pelo histórico, quando aplicável.",
              ]}
              onCancel={() => setConfirming(false)}
              onConfirm={() => (plan.secondConfirm ? setSecondStep(true) : execute())}
            />
          ) : (
            <ConfirmDialog
              tone="danger"
              icon="shield-alert"
              title="Segunda confirmação — plano grande"
              subtitle={`Este plano libera ${formatBytes(plan.freedOrMoved)} em ${plan.items.length} itens. Planos grandes pedem uma confirmação extra.`}
              confirmLabel="Executar agora"
              confirmWord="EXECUTAR"
              bullets={[
                "A segunda confirmação não pode ser pulada nem automatizada.",
                "O agente de IA não tem acesso a esta etapa.",
                "Ter permissão de admin não relaxa nenhuma regra.",
              ]}
              onCancel={() => setSecondStep(false)}
              onConfirm={execute}
            />
          )}
        </>
      )}

      {confirmUndo && plan && (
        <ConfirmDialog
          tone="primary"
          icon="undo"
          title="Desfazer este plano?"
          subtitle="O histórico reverte o que for possível. Itens que deixaram de existir são apenas relatados."
          confirmLabel="Desfazer"
          bullets={[
            "Arquivos na Lixeira são restaurados para o caminho original.",
            "Movimentos são revertidos; conflitos aparecem no relatório.",
            "O desfazer também fica no histórico de auditoria.",
          ]}
          onCancel={() => setConfirmUndo(false)}
          onConfirm={() => {
            updatePlan(plan.id, { status: "desfeito", undoneAt: new Date().toISOString() });
            setConfirmUndo(false);
            toast({ tone: "ok", title: "Plano desfeito", body: "O histórico registrou a reversão." });
          }}
        />
      )}
    </div>
  );
}
