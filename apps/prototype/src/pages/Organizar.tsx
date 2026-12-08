import { useState } from "react";
import { Card, CardHead, Alert, Stepper, Empty } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { useAppearance } from "../lib/appearance";
import { categoriasComCor } from "../lib/categorias";
import { files, type Plan } from "../data/mock";
import { formatBytes, formatDate } from "../lib/format";
import { Thumb } from "../components/FileTable";
import { ConfirmDialog } from "../components/ConfirmDialog";

const estado: Record<Plan["status"], { cls: string; label: string }> = {
  rascunho: { cls: "badge--neutral", label: "Rascunho" },
  aguardando: { cls: "badge--warn", label: "Esperando você" },
  executado: { cls: "badge--ok", label: "Feito" },
  desfeito: { cls: "badge--neutral", label: "Desfeito" },
  cancelado: { cls: "badge--danger", label: "Cancelado" },
};

const PASSOS = ["Preparar", "Conferir", "Confirmar", "Fazer", "Guardar no histórico"];

export function Organizar() {
  const { plans, updatePlan, toast, openPreview } = useStore();
  const { categoryColors } = useAppearance();
  const [activeId, setActiveId] = useState<string>(plans[0]?.id ?? "");
  const [confirming, setConfirming] = useState(false);
  const [secondStep, setSecondStep] = useState(false);
  const [confirmUndo, setConfirmUndo] = useState(false);

  const cores = Object.fromEntries(categoriasComCor(categoryColors).map((c) => [c.id, c.color]));
  const plan = plans.find((p) => p.id === activeId) ?? plans[0];
  const items = plan?.items.map((i) => ({ item: i, file: files.find((f) => f.id === i.fileId)! })) ?? [];

  const step =
    plan?.status === "aguardando"
      ? 1
      : plan?.status === "executado"
        ? 4
        : plan?.status === "desfeito"
          ? 4
          : plan?.status === "cancelado"
            ? 1
            : 0;

  const bloqueados = items.filter((x) => x.file?.protectedPath || x.file?.openNow);

  const executar = () => {
    if (!plan) return;
    updatePlan(plan.id, {
      status: "executado",
      executedAt: new Date().toISOString(),
      confirmedAt: new Date().toISOString(),
    });
    toast({
      tone: "ok",
      title: "Feito",
      body: "Tudo fica guardado no histórico. Se mudar de ideia, use Desfazer.",
    });
    setConfirming(false);
    setSecondStep(false);
  };

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Organizar</p>
          <h1 className="page-title">Ver antes, decidir depois</h1>
          <p className="page-sub">
            Toda mudança no seu computador passa por aqui: você vê a lista, confirma e só então o
            DiskMind faz. Se mudar de ideia, dá para desfazer.
          </p>
        </div>
      </div>

      <div className="grid" style={{ gridTemplateColumns: "320px minmax(0, 1fr)" }}>
        <div className="stack" style={{ gap: "var(--sp-3)" }}>
          <Card>
            <CardHead title="Preparados e histórico" sub={`${plans.length} no total`} icon="plan" />
            <div className="list">
              {plans.map((p) => {
                const st = estado[p.status];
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
                        {formatDate(p.createdAt, false)} · {p.items.length} arquivos ·{" "}
                        {formatBytes(p.freedOrMoved, 1)}
                      </small>
                    </div>
                    <span className={`badge ${st.cls}`} style={{ fontSize: 9.5 }}>
                      {st.label}
                    </span>
                  </button>
                );
              })}
            </div>
          </Card>

          <Card>
            <CardHead title="Como funciona" icon="shield" />
            <div className="card__body" style={{ display: "grid", gap: 10 }}>
              {[
                "Você vê a lista antes de qualquer coisa",
                "Você confirma: nada acontece sem isso",
                "Arquivos abertos ou protegidos ficam de fora",
                "O que sai vai para a Lixeira",
                "Dá para desfazer o que foi movido",
              ].map((t) => (
                <div key={t} className="row-gap" style={{ gap: 8, alignItems: "flex-start" }}>
                  <Icon name="check" size={12} style={{ color: "var(--ok)", flex: "none", marginTop: 4 }} />
                  <span className="tiny" style={{ color: "var(--text-soft)" }}>{t}</span>
                </div>
              ))}
            </div>
          </Card>
        </div>

        {!plan ? (
          <Card>
            <Empty
              title="Nada preparado ainda"
              hint="Escolha arquivos em Arquivos ou em Limpeza e prepare uma organização."
            />
          </Card>
        ) : (
          <div className="stack" style={{ gap: "var(--sp-4)" }}>
            <Card>
              <CardHead
                title={plan.name}
                sub={`${plan.items.length} arquivos · preparado em ${formatDate(plan.createdAt)}${
                  plan.origin === "agente" ? " · sugerido pelo assistente" : ""
                }`}
                icon="plan"
                actions={<span className={`badge ${estado[plan.status].cls}`}>{estado[plan.status].label}</span>}
              />
              <div className="card__body" style={{ display: "grid", gap: "var(--sp-4)" }}>
                <Stepper steps={PASSOS} current={step} />

                <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(150px, 1fr))", gap: "var(--sp-3)" }}>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Espaço a liberar</div>
                    <div className="stat__value" style={{ fontSize: "var(--fs-xl)" }}>
                      {formatBytes(plan.freedOrMoved, 2)}
                    </div>
                  </div>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Arquivos</div>
                    <div className="stat__value" style={{ fontSize: "var(--fs-xl)" }}>{plan.items.length}</div>
                  </div>
                  <div className="card card--flat" style={{ padding: 12 }}>
                    <div className="tiny faint">Onde</div>
                    <div className="stat__value" style={{ fontSize: "var(--fs-xl)" }}>
                      <span className="mono">{plan.volumes.join(" ")}</span>
                    </div>
                  </div>
                </div>

                {plan.status === "aguardando" && bloqueados.length > 0 && (
                  <Alert tone="warn" icon="alert">
                    <b>{bloqueados.length} arquivo(s) vão ficar de fora.</b>
                    <p>{bloqueados.map((b) => b.file.name).join(" · ")} — está protegido ou aberto agora.</p>
                  </Alert>
                )}

                {plan.conflicts.length > 0 && (
                  <Alert tone="warn" icon="copy">
                    <b>Um nome repetido foi resolvido</b>
                    <p>{plan.conflicts[0]}</p>
                  </Alert>
                )}

                <div>
                  <h3 className="section-title">
                    O que vai acontecer
                    <span className="section-title__hint">toque na miniatura para conferir o conteúdo</span>
                  </h3>
                  <div className="table-wrap card card--flat" style={{ overflow: "hidden" }}>
                    <table className="table">
                      <thead>
                        <tr>
                          <th style={{ width: 38 }} />
                          <th>Arquivo</th>
                          <th>O que acontece</th>
                          <th className="is-num">Tamanho</th>
                          <th>Estado</th>
                        </tr>
                      </thead>
                      <tbody>
                        {items.map(({ item, file }) => {
                          const fora = file.protectedPath || file.openNow;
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
                                  <Icon name={item.action === "apagar" ? "trash" : "move"} size={10} />
                                  {item.action === "apagar" ? "Vai para a Lixeira" : "Vai para outra pasta"}
                                </span>
                                {item.target && <div className="tiny faint mono">{item.target}</div>}
                                <div className="tiny faint" style={{ marginTop: 3 }}>
                                  <span className="swatch" style={{ background: cores[file.category], display: "inline-block", marginRight: 5 }} />
                                  {file.category.replace("-", " ")}
                                </div>
                              </td>
                              <td className="is-num mono">{formatBytes(file.size)}</td>
                              <td>
                                {fora ? (
                                  <span className="badge badge--warn">
                                    <Icon name="ban" size={10} /> fica de fora
                                  </span>
                                ) : plan.status === "executado" ? (
                                  <span className="badge badge--ok">
                                    <Icon name="check" size={10} /> feito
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
                      ? "Você confirma duas vezes: uma para autorizar e outra se o plano for grande. Digitar a palavra é a sua autorização."
                      : plan.status === "executado"
                        ? "Tudo registrado no histórico. Se mudar de ideia, use Desfazer."
                        : "Esta organização foi encerrada. Nada mais será feito."}
                  </div>
                  <div className="row-gap">
                    {plan.status === "aguardando" && (
                      <>
                        <button
                          className="btn btn--ghost"
                          onClick={() => {
                            updatePlan(plan.id, { status: "cancelado" });
                            toast({ tone: "info", title: "Cancelado", body: "Nenhum arquivo foi tocado." });
                          }}
                        >
                          Cancelar
                        </button>
                        <button className="btn btn--primary" onClick={() => setConfirming(true)}>
                          <Icon name="check" size={14} /> Confirmar e fazer
                        </button>
                      </>
                    )}
                    {plan.status === "executado" && (
                      <button className="btn btn--quiet" onClick={() => setConfirmUndo(true)}>
                        <Icon name="undo" size={14} /> Desfazer
                      </button>
                    )}
                  </div>
                </div>
              </div>
            </Card>

            <Card>
              <CardHead title="Histórico desta organização" icon="history" />
              <div className="card__body">
                <ol className="stack" style={{ listStyle: "none", padding: 0, margin: 0, gap: 0 }}>
                  {[
                    { t: "Você preparou a lista", at: plan.createdAt, who: plan.origin === "agente" ? "sugestão do assistente" : "você" },
                    { t: "Você conferiu os arquivos", at: plan.createdAt, who: "você" },
                    plan.confirmedAt ? { t: "Você confirmou", at: plan.confirmedAt, who: "você" } : null,
                    plan.executedAt ? { t: "DiskMind fez a mudança", at: plan.executedAt, who: "DiskMind" } : null,
                    plan.undoneAt ? { t: "Você desfez", at: plan.undoneAt, who: "você" } : null,
                  ]
                    .filter(Boolean)
                    .map((e, i, arr) => {
                      const ev = e!;
                      return (
                        <li key={i} style={{ display: "flex", gap: 12, paddingBottom: i === arr.length - 1 ? 0 : 14 }}>
                          <div style={{ display: "grid", justifyItems: "center", gap: 2, flex: "none" }}>
                            <span style={{ width: 9, height: 9, borderRadius: 999, background: "var(--primary)", marginTop: 5 }} />
                            {i < arr.length - 1 && (
                              <span style={{ width: 1, flex: 1, background: "var(--divider)", minHeight: 18 }} />
                            )}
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
                <b>Anotado</b>
                <p>{plan.warnings.join(" · ")}</p>
              </Alert>
            )}
          </div>
        )}
      </div>

      {confirming && plan && !secondStep && (
        <ConfirmDialog
          tone="danger"
          icon="check"
          title="Confirmar esta organização?"
          subtitle="Esta é a sua autorização. Se algo mudar até a hora de fazer, o DiskMind deixa o arquivo de fora."
          confirmLabel={plan.secondConfirm ? "Continuar" : "Confirmar agora"}
          confirmWord="CONFIRMAR"
          bullets={[
            `${items.length} arquivos · ${formatBytes(plan.freedOrMoved)}`,
            "Os arquivos vão para a Lixeira, não são apagados de vez.",
            "Arquivos que mudaram depois da busca ficam de fora.",
            plan.origin === "agente"
              ? "Sugestões do assistente nunca se confirmam sozinhas."
              : "Você pode desfazer depois pelo histórico.",
          ]}
          onCancel={() => setConfirming(false)}
          onConfirm={() => (plan.secondConfirm ? setSecondStep(true) : executar())}
        />
      )}

      {confirming && plan && secondStep && (
        <ConfirmDialog
          tone="danger"
          icon="shield-alert"
          title="Só mais uma confirmação"
          subtitle={`Esta organização mexe em ${formatBytes(plan.freedOrMoved)} de uma vez. Por isso o DiskMind confere com você mais uma vez.`}
          confirmLabel="Fazer agora"
          confirmWord="CONFIRMAR"
          bullets={[
            "Planos grandes sempre pedem esta segunda confirmação.",
            "Só você pode autorizar — nem o assistente consegue.",
            "Se algum arquivo estiver aberto, ele fica de fora.",
          ]}
          onCancel={() => setSecondStep(false)}
          onConfirm={executar}
        />
      )}

      {confirmUndo && plan && (
        <ConfirmDialog
          tone="primary"
          icon="undo"
          title="Desfazer esta organização?"
          subtitle="O DiskMind volta atrás no que for possível e conta o que não deu."
          confirmLabel="Desfazer"
          bullets={[
            "Arquivos na Lixeira voltam para o lugar de antes.",
            "Mudanças de pasta são desfeitas; nomes repetidos aparecem no resumo.",
            "O desfazer também fica no histórico.",
          ]}
          onCancel={() => setConfirmUndo(false)}
          onConfirm={() => {
            updatePlan(plan.id, { status: "desfeito", undoneAt: new Date().toISOString() });
            setConfirmUndo(false);
            toast({ tone: "ok", title: "Desfeito", body: "Seus arquivos voltaram para o lugar de antes." });
          }}
        />
      )}
    </div>
  );
}
