import { useState } from "react";
import { Card, CardHead, Alert, TrustPill } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { auditLog, capabilities } from "../data/mock";
import { formatDate } from "../lib/format";
import { ConfirmDialog } from "../components/ConfirmDialog";

const riskBadge = {
  nenhum: "badge--ok",
  baixo: "badge--primary",
  médio: "badge--warn",
} as const;

export function Permissoes() {
  const { toast } = useStore();
  const [activeId, setActiveId] = useState(capabilities[0].id);
  const [showConsent, setShowConsent] = useState(false);
  const [showRevoke, setShowRevoke] = useState(false);
  const [granted, setGranted] = useState<Record<string, boolean>>(
    Object.fromEntries(capabilities.map((c) => [c.id, c.status === "concedida"])),
  );

  const cap = capabilities.find((c) => c.id === activeId)!;

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Permissões</p>
          <h1 className="page-title">Admin só quando necessário</h1>
          <p className="page-sub">
            O app nunca se eleva sozinho. Admin existe só num helper separado, com lista fechada de
            capacidades — e toda capacidade privilegiada na primeira versão é somente leitura.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--quiet" onClick={() => setShowRevoke(true)}>
            <Icon name="ban" size={14} /> Revogar admin agora
          </button>
        </div>
      </div>

      <Alert tone="info" icon="shield">
        <b>Admin nesta sessão: 2 capacidades, expira em 41 min.</b>
        <p>
          Você concedeu por sessão. Ao revogar, o DiskMind envia um encerramento imediato ao helper e a
          tela volta a mostrar o selo <strong>Estimado</strong> onde dependia de admin.
        </p>
      </Alert>

      <div className="grid grid--sidebar">
        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          <Card>
            <CardHead title="Catálogo de capacidades" sub="Lista fechada — o helper não executa nada fora dela" icon="key" />
            <div className="list">
              {capabilities.map((c) => {
                const on = granted[c.id];
                return (
                  <button
                    key={c.id}
                    className="list__row"
                    onClick={() => setActiveId(c.id)}
                    style={
                      c.id === activeId
                        ? { background: "var(--active-bg)", boxShadow: "inset 3px 0 0 var(--primary)" }
                        : undefined
                    }
                  >
                    <span
                      className="list__icon"
                      style={{
                        background: on ? "var(--ok-soft)" : "var(--surface-3)",
                        color: on ? "var(--ok)" : "var(--text-muted)",
                      }}
                    >
                      <Icon name={on ? "shield" : "lock"} size={15} />
                    </span>
                    <div className="list__main">
                      <b>{c.plain}</b>
                      <small>
                        <span className="mono">{c.id}</span> · escopo {c.scope}
                      </small>
                    </div>
                    <div className="list__meta">
                      <span className={`badge ${riskBadge[c.risk]}`}>risco {c.risk}</span>
                      {on ? <TrustPill kind="admin" label="concedida" /> : <span className="badge badge--neutral">disponível</span>}
                    </div>
                  </button>
                );
              })}
            </div>
          </Card>

          <Card>
            <CardHead title="Auditoria do helper" sub="Cada operação privilegiada fica registrada" icon="history" />
            <div className="table-wrap">
              <table className="table">
                <thead>
                  <tr>
                    <th>Quando</th>
                    <th>Capacidade</th>
                    <th>Escopo</th>
                    <th>Resultado</th>
                    <th className="is-num">Duração</th>
                    <th className="is-num">PID</th>
                  </tr>
                </thead>
                <tbody>
                  {auditLog.map((a, i) => (
                    <tr key={i}>
                      <td className="mono tiny">{formatDate(a.at)}</td>
                      <td className="mono small">{a.capability}</td>
                      <td className="tiny muted">{a.scope}</td>
                      <td>
                        <span className={`badge ${a.result.startsWith("sucesso") ? "badge--ok" : "badge--danger"}`}>
                          {a.result}
                        </span>
                      </td>
                      <td className="is-num mono tiny">{a.duration}</td>
                      <td className="is-num mono tiny">{a.pid ?? "—"}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Card>
        </div>

        {/* ----------------------- cartão de consentimento ---------------------- */}
        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          <Card>
            <CardHead
              title="Cartão de consentimento"
              sub="Mostrado antes do UAC aparecer"
              icon="shield-alert"
              actions={<span className={`badge ${riskBadge[cap.risk]}`}>risco {cap.risk}</span>}
            />
            <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)" }}>
              <div className="row-gap" style={{ justifyContent: "space-between" }}>
                <div>
                  <div className="small" style={{ fontWeight: 650 }}>{cap.name}</div>
                  <div className="tiny faint mono">{cap.id}</div>
                </div>
                <span className={`badge ${granted[cap.id] ? "badge--ok" : "badge--neutral"}`}>
                  {granted[cap.id] ? "concedida" : "não concedida"}
                </span>
              </div>

              <div className="callout-fixed">
                <h4>
                  <Icon name="lock" size={11} /> Texto fixo e revisado — sempre visível
                </h4>
                <p><strong>O que vai acontecer:</strong> {cap.what}</p>
                <p><strong>Impacto:</strong> {cap.impact}</p>
                <p><strong>Por que pede permissão:</strong> {cap.why}</p>
                <p><strong>Se você recusar:</strong> {cap.ifRefuse}</p>
              </div>

              <div className="callout-fixed" style={{ borderLeftColor: "var(--brand-500)" }}>
                <h4>
                  <Icon name="sparkles" size={11} /> Reescrita em linguagem simples (agente)
                </h4>
                <p>
                  “{cap.plain}.” Em termos simples: o DiskMind vai <em>{cap.plain.toLowerCase()}</em> e
                  nada mais. Se esta reescrita contradisser o texto fixo acima, ela é descartada e só o
                  texto fixo aparece.
                </p>
              </div>

              <dl className="meta-list">
                <div><dt>Escopo</dt><dd>{cap.scope}</dd></div>
                <div><dt>Reversível</dt><dd>{cap.reversible}</dd></div>
                <div><dt>Sem admin</dt><dd>{cap.noAdmin}</dd></div>
                <div><dt>Prazo</dt><dd>{cap.expiresIn ?? "definido ao conceder"}</dd></div>
              </dl>

              <div className="stack" style={{ gap: 8 }}>
                <button
                  className="btn btn--primary"
                  disabled={granted[cap.id]}
                  onClick={() => setShowConsent(true)}
                  style={{ justifyContent: "flex-start" }}
                >
                  <Icon name="key" size={14} /> Autorizar só desta vez
                </button>
                <button
                  className="btn btn--quiet"
                  disabled={granted[cap.id]}
                  onClick={() => {
                    setGranted((g) => ({ ...g, [cap.id]: true }));
                    toast({
                      tone: "ok",
                      title: "Admin concedido para a sessão",
                      body: "O helper foi aberto pelo UAC e encerra sozinho ao final.",
                    });
                  }}
                  style={{ justifyContent: "flex-start" }}
                >
                  <Icon name="clock" size={14} /> Autorizar nesta sessão
                </button>
                <button
                  className="btn btn--ghost"
                  onClick={() => toast({ tone: "info", title: "Recusado", body: "A função continua no modo sem admin, com selo Estimado." })}
                  style={{ justifyContent: "flex-start" }}
                >
                  <Icon name="x" size={14} /> Agora não
                </button>
              </div>
            </div>
          </Card>

          <Card>
            <CardHead title="Proteções ativas" icon="shield" />
            <div className="card__body" style={{ display: "grid", gap: 10 }}>
              {[
                ["Helper separado, efêmero", "Vive só enquanto há trabalho"],
                ["Lista fechada", "Só capacidades do catálogo"],
                ["Canal privado com nome aleatório", "Acesso restrito ao usuário atual"],
                ["Verificação mútua PID + executável", "Helper e daemon se conferem"],
                ["Token de uso único", "MAC, prazo, params_hash, sessão"],
                ["Inatividade de 10 min", "Helper encerra sozinho"],
              ].map(([t, d]) => (
                <div key={t} className="row-gap" style={{ gap: 9, alignItems: "flex-start" }}>
                  <Icon name="check-circle" size={13} style={{ color: "var(--ok)", flex: "none", marginTop: 2 }} />
                  <div>
                    <div className="small" style={{ fontWeight: 600 }}>{t}</div>
                    <div className="tiny muted">{d}</div>
                  </div>
                </div>
              ))}
            </div>
          </Card>
        </div>
      </div>

      {showConsent && (
        <ConfirmDialog
          tone="primary"
          icon="shield-alert"
          title="Autorizar esta capacidade?"
          subtitle="A janela do UAC vai aparecer em seguida. Nenhum programa consegue clicar nela por você."
          confirmLabel="Autorizar e abrir UAC"
          confirmWord="AUTORIZAR"
          bullets={[
            `Capacidade: ${cap.name} (${cap.id})`,
            `Escopo: ${cap.scope} — pastas protegidas são recusadas`,
            "O token será de uso único e ligado aos parâmetros exatos.",
            "O helper encerra por conclusão, por inatividade (10 min) ou quando você revogar.",
          ]}
          onCancel={() => setShowConsent(false)}
          onConfirm={() => {
            setGranted((g) => ({ ...g, [cap.id]: true }));
            setShowConsent(false);
            toast({
              tone: "ok",
              title: "Consentimento registrado",
              body: `${cap.id} · token de uso único · auditoria ativa`,
            });
          }}
        />
      )}

      {showRevoke && (
        <ConfirmDialog
          tone="danger"
          icon="ban"
          title="Revogar todo o admin desta sessão?"
          subtitle="O helper recebe um encerramento imediato e sai. Nada pendente é interrompido pela metade: operações em curso são canceladas com segurança."
          confirmLabel="Revogar agora"
          bullets={[
            "O canal do helper é encerrado e não aceita novas conexões.",
            "A tela passa a mostrar o selo Estimado onde dependia de admin.",
            "A varredura continua funcionando, só mais lenta.",
          ]}
          onCancel={() => setShowRevoke(false)}
          onConfirm={() => {
            setGranted(Object.fromEntries(capabilities.map((c) => [c.id, false])));
            setShowRevoke(false);
            toast({ tone: "warn", title: "Admin revogado", body: "Helper encerrado. Modo somente leitura normal." });
          }}
        />
      )}
    </div>
  );
}
