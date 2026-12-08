import { useState } from "react";
import { Card, CardHead, Alert } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";
import { auditLog } from "../data/mock";
import { formatDate } from "../lib/format";
import { ConfirmDialog } from "../components/ConfirmDialog";

/**
 * Tela em linguagem de uso. Nada aqui cita "MFT", "USN", "ETW", "helper" ou
 * "token": o usuário só precisa saber o que muda, o que acontece e como parar.
 */
const PEDIDOS = [
  {
    id: "rapidez",
    titulo: "Encontrar os arquivos bem mais rápido",
    simples: "Mapear tudo em segundos em vez de minutos",
    semPermissao: "A busca continua, só que mais devagar",
    risco: "nenhum",
    reversivel: "Sim — nada é alterado",
    concedido: true,
    oQue: "O DiskMind vai ler a lista oficial de arquivos do disco C: para mapear tudo em segundos.",
    impacto:
      "Nada será alterado, movido ou apagado: é só leitura. O computador pode ficar um pouco mais lento por cerca de um minuto.",
    porque: "O Windows só libera essa lista para quem tem permissão de administrador.",
    seRecusar: "A busca continua funcionando normalmente, só demora mais.",
  },
  {
    id: "novidades",
    titulo: "Saber o que mudou desde a última busca",
    simples: "Atualizar sem reler o disco inteiro",
    semPermissao: "O DiskMind compara pasta por pasta",
    risco: "nenhum",
    reversivel: "Sim — nada é alterado",
    concedido: true,
    oQue: "O DiskMind vai consultar o registro de mudanças do Windows para saber o que entrou ou saiu.",
    impacto: "Só leitura. A atualização fica muito mais rápida e leve.",
    porque: "Esse registro também é restrito a administradores.",
    seRecusar: "A atualização funciona, comparando pasta por pasta.",
  },
  {
    id: "abertos",
    titulo: "Ver quais arquivos estão abertos em outros programas",
    simples: "Evitar mexer em um arquivo em uso",
    semPermissao: "O DiskMind só enxerga o que você abriu",
    risco: "baixo",
    reversivel: "Sim — nada é alterado",
    concedido: false,
    oQue: "O DiskMind vai listar quais programas estão usando arquivos neste computador.",
    impacto: "Só leitura, por alguns segundos. Ajuda a não atrapalhar o que está aberto.",
    porque: "Sem essa permissão, o Windows não mostra os programas de outras pessoas.",
    seRecusar: "Um arquivo em uso pode não ser percebido a tempo.",
  },
  {
    id: "historico",
    titulo: "Ver quando cada programa foi aberto por último",
    simples: "Melhorar a estimativa de “sem uso há muito tempo”",
    semPermissao: "O DiskMind usa a data dos arquivos",
    risco: "baixo",
    reversivel: "Sim — nada é alterado",
    concedido: false,
    oQue: "O DiskMind vai consultar o histórico de programas abertos para estimar o último uso.",
    impacto: "Só leitura. Deixa as sugestões de limpeza mais certeiras.",
    porque: "O Windows guarda esse histórico em uma área restrita.",
    seRecusar: "A estimativa continua, só menos precisa.",
  },
  {
    id: "tempo-real",
    titulo: "Acompanhar o uso dos arquivos ao vivo",
    simples: "Ver o que está sendo lido e gravado agora",
    semPermissao: "Este recurso fica indisponível",
    risco: "médio",
    reversivel: "Sim — o acompanhamento termina sozinho",
    concedido: false,
    oQue: "O DiskMind vai acompanhar, por um tempo, quais arquivos estão sendo usados.",
    impacto: "Pode deixar o computador mais lento enquanto durar. Termina sozinho.",
    porque: "O Windows só permite esse acompanhamento com permissão de administrador.",
    seRecusar: "Nada mais é afetado: as outras funções continuam iguais.",
  },
];

export function Permissao() {
  const { toast } = useStore();
  const [activeId, setActiveId] = useState(PEDIDOS[0].id);
  const [concedidos, setConcedidos] = useState<Record<string, boolean>>(
    Object.fromEntries(PEDIDOS.map((p) => [p.id, p.concedido])),
  );
  const [showConsent, setShowConsent] = useState(false);
  const [showRevoke, setShowRevoke] = useState(false);

  const pedido = PEDIDOS.find((p) => p.id === activeId)!;
  const totalConcedidos = Object.values(concedidos).filter(Boolean).length;

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Permissão de administrador</p>
          <h1 className="page-title">Quando o DiskMind precisa de mais acesso</h1>
          <p className="page-sub">
            Algumas informações o Windows só libera com a sua autorização. Quando isso acontecer, você
            vê exatamente o que vai ser feito — e pode dizer não sem quebrar nada.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--quiet" onClick={() => setShowRevoke(true)} disabled={totalConcedidos === 0}>
            <Icon name="ban" size={14} /> Remover todos os acessos
          </button>
        </div>
      </div>

      <Alert tone="info" icon="shield">
        <b>
          {totalConcedidos === 0
            ? "Nenhum acesso extra liberado agora."
            : `${totalConcedidos} acesso(s) liberado(s) nesta sessão · termina em 41 min.`}
        </b>
        <p>
          Você pode remover quando quiser: o acesso acaba na hora e as informações que dependiam dele
          passam a aparecer como <strong>Estimado</strong>.
        </p>
      </Alert>

      <div className="grid grid--sidebar">
        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          <Card>
            <CardHead title="O que pode ser liberado" sub="Nada fora desta lista acontece" icon="key" />
            <div className="list">
              {PEDIDOS.map((p) => {
                const on = concedidos[p.id];
                return (
                  <button
                    key={p.id}
                    className="list__row"
                    onClick={() => setActiveId(p.id)}
                    style={
                      p.id === activeId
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
                      <b>{p.titulo}</b>
                      <small>{p.simples}</small>
                    </div>
                    <div className="list__meta">
                      <span className={`badge ${p.risco === "médio" ? "badge--warn" : "badge--ok"}`}>
                        risco {p.risco}
                      </span>
                      {on ? (
                        <span className="badge badge--ok">liberado</span>
                      ) : (
                        <span className="badge badge--neutral">não liberado</span>
                      )}
                    </div>
                  </button>
                );
              })}
            </div>
          </Card>

          <Card>
            <CardHead title="O que já foi feito" sub="Tudo fica registrado para você conferir" icon="history" />
            <div className="table-wrap">
              <table className="table">
                <thead>
                  <tr>
                    <th>Quando</th>
                    <th>O que foi feito</th>
                    <th>Em qual lugar</th>
                    <th>Resultado</th>
                  </tr>
                </thead>
                <tbody>
                  {auditLog.map((a, i) => (
                    <tr key={i}>
                      <td className="mono tiny">{formatDate(a.at)}</td>
                      <td className="small">
                        {a.capability === "ReadMft"
                          ? "Mapear os arquivos"
                          : a.capability === "ReadUsnJournal"
                            ? "Ver o que mudou"
                            : "Ver arquivos em uso"}
                      </td>
                      <td className="tiny muted">{a.scope === "Sessão" ? "sessão" : `disco ${a.scope}`}</td>
                      <td>
                        <span className={`badge ${a.result.startsWith("sucesso") ? "badge--ok" : "badge--danger"}`}>
                          {a.result.startsWith("sucesso") ? "deu certo" : "não foi feito"}
                        </span>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </Card>
        </div>

        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          <Card>
            <CardHead
              title="Pedido de acesso"
              sub="Aparece antes de qualquer pedido do Windows"
              icon="shield-alert"
              actions={<span className={`badge ${pedido.risco === "médio" ? "badge--warn" : "badge--ok"}`}>risco {pedido.risco}</span>}
            />
            <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)" }}>
              <div className="row-gap" style={{ justifyContent: "space-between" }}>
                <div style={{ minWidth: 0 }}>
                  <div className="small" style={{ fontWeight: 650 }}>{pedido.titulo}</div>
                  <div className="tiny faint">{pedido.simples}</div>
                </div>
                <span className={`badge ${concedidos[pedido.id] ? "badge--ok" : "badge--neutral"}`}>
                  {concedidos[pedido.id] ? "liberado" : "não liberado"}
                </span>
              </div>

              <div className="callout-fixed">
                <h4>
                  <Icon name="shield" size={11} /> O que vai acontecer
                </h4>
                <p><strong>O que será feito:</strong> {pedido.oQue}</p>
                <p><strong>Impacto:</strong> {pedido.impacto}</p>
                <p><strong>Por que precisa:</strong> {pedido.porque}</p>
                <p><strong>Se você recusar:</strong> {pedido.seRecusar}</p>
              </div>

              <dl className="meta-list">
                <div><dt>Sem essa permissão</dt><dd>{pedido.semPermissao}</dd></div>
                <div><dt>Dá para desfazer?</dt><dd>{pedido.reversivel}</dd></div>
                <div><dt>Duração</dt><dd>Só desta vez ou até você remover</dd></div>
              </dl>

              <div className="stack" style={{ gap: 8 }}>
                <button
                  className="btn btn--primary"
                  disabled={concedidos[pedido.id]}
                  onClick={() => setShowConsent(true)}
                  style={{ justifyContent: "flex-start" }}
                >
                  <Icon name="key" size={14} /> Permitir só desta vez
                </button>
                <button
                  className="btn btn--quiet"
                  disabled={concedidos[pedido.id]}
                  onClick={() => {
                    setConcedidos((g) => ({ ...g, [pedido.id]: true }));
                    toast({
                      tone: "ok",
                      title: "Permissão liberada",
                      body: "Aparece uma janela do Windows pedindo confirmação. Você pode remover quando quiser.",
                    });
                  }}
                  style={{ justifyContent: "flex-start" }}
                >
                  <Icon name="clock" size={14} /> Permitir nesta sessão
                </button>
                <button
                  className="btn btn--ghost"
                  onClick={() =>
                    toast({
                      tone: "info",
                      title: "Sem problemas",
                      body: "O DiskMind continua funcionando, com algumas informações marcadas como Estimado.",
                    })
                  }
                  style={{ justifyContent: "flex-start" }}
                >
                  <Icon name="x" size={14} /> Agora não
                </button>
              </div>
            </div>
          </Card>

          <Card>
            <CardHead title="Suas proteções" icon="shield" />
            <div className="card__body" style={{ display: "grid", gap: 10 }}>
              {[
                ["O DiskMind nunca pede sozinho", "Só o Windows concede, e só com você autorizando"],
                ["Só leitura", "Nesta versão, nada é alterado com essa permissão"],
                ["Só o que está na lista", "Nada fora das opções acima acontece"],
                ["Você vê antes", "A explicação aparece antes da janela do Windows"],
                ["Pode parar na hora", "Remover o acesso encerra tudo imediatamente"],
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
          title="Permitir este acesso?"
          subtitle="Depois desta confirmação, o Windows vai mostrar uma janela pedindo a sua autorização."
          confirmLabel="Permitir"
          confirmWord="PERMITIR"
          bullets={[
            pedido.titulo,
            `Onde: ${pedido.semPermissao === "Indisponível" ? "sessão atual" : "disco C:"}`,
            "Você pode remover o acesso quando quiser.",
            "Nada é alterado, movido ou apagado.",
          ]}
          onCancel={() => setShowConsent(false)}
          onConfirm={() => {
            setConcedidos((g) => ({ ...g, [pedido.id]: true }));
            setShowConsent(false);
            toast({ tone: "ok", title: "Permissão liberada", body: "Você pode remover em Permissão de administrador." });
          }}
        />
      )}

      {showRevoke && (
        <ConfirmDialog
          tone="danger"
          icon="ban"
          title="Remover todos os acessos?"
          subtitle="Tudo o que dependia dessa permissão para de funcionar na hora. Nada é perdido."
          confirmLabel="Remover agora"
          bullets={[
            "As informações que dependiam disso passam a aparecer como Estimado.",
            "A busca continua funcionando, só mais devagar.",
            "Você pode permitir outra vez quando precisar.",
          ]}
          onCancel={() => setShowRevoke(false)}
          onConfirm={() => {
            setConcedidos(Object.fromEntries(PEDIDOS.map((p) => [p.id, false])));
            setShowRevoke(false);
            toast({ tone: "warn", title: "Acessos removidos", body: "O DiskMind volta ao normal, com menos detalhes." });
          }}
        />
      )}
    </div>
  );
}
