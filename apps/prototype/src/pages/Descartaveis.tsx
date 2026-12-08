import { useMemo, useState } from "react";
import { Card, CardHead, Bar, Alert, Empty } from "../components/ui";
import { Icon } from "../components/Icons";
import { FileTable } from "../components/FileTable";
import { useStore } from "../lib/store";
import { disposableReasons, files } from "../data/mock";
import { formatBytes, formatNumber } from "../lib/format";

export function Descartaveis() {
  const { selected, clearSelected, addPlan, go, toast, deferred } = useStore();
  const [reason, setReason] = useState<string | null>(null);
  const [minScore, setMinScore] = useState(0);

  const candidates = useMemo(
    () =>
      files
        .filter((f) => f.disposable && !deferred.has(f.id))
        .filter((f) => (minScore ? (f.disposableScore ?? 0) >= minScore : true))
        .sort((a, b) => (b.disposableScore ?? 0) - (a.disposableScore ?? 0)),
    [deferred, minScore],
  );

  const selectedFiles = files.filter((f) => selected.has(f.id));
  const totalCandidate = candidates.reduce((s, f) => s + f.size, 0);

  const preparePlan = () => {
    const usable = selectedFiles.filter((f) => !f.protectedPath && !f.openNow);
    if (usable.length === 0) {
      toast({
        tone: "warn",
        title: "Nenhum item pode entrar no plano",
        body: "Itens protegidos ou abertos por um programa são sempre pulados.",
      });
      return;
    }
    addPlan({
      name: `Limpeza — ${usable.length} ${usable.length === 1 ? "item" : "itens"}`,
      status: "aguardando",
      items: usable.map((f) => ({ fileId: f.id, action: "apagar" as const })),
      freedOrMoved: usable.reduce((s, f) => s + f.size, 0),
      volumes: [...new Set(usable.map((f) => f.volume))],
      conflicts: [],
      warnings: [
        `${usable.length} itens vão para a Lixeira; exclusão permanente exige confirmação separada.`,
      ],
      origin: "humano" as const,
      secondConfirm: usable.reduce((s, f) => s + f.size, 0) > 5_000_000_000,
    });
    clearSelected();
    toast({
      tone: "ok",
      title: "Plano preparado",
      body: "Nada foi apagado. Revise a prévia e confirme para executar.",
    });
    go("planos");
  };

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Descartáveis</p>
          <h1 className="page-title">O que provavelmente pode sair</h1>
          <p className="page-sub">
            Cada sugestão traz o motivo por extenso. O DiskMind nunca marca nada sozinho — esta lista
            é uma proposta, e só vira ação quando você prepara um plano e confirma.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--quiet" onClick={() => toast({ tone: "info", title: "Análise recalculada", body: "Duplicatas comparadas por BLAKE3 sob demanda." })}>
            <Icon name="refresh" size={14} /> Recalcular
          </button>
          <button className="btn btn--primary" disabled={selected.size === 0} onClick={preparePlan}>
            <Icon name="plan" size={14} /> Preparar plano ({selected.size})
          </button>
        </div>
      </div>

      <Alert tone="warn" icon="shield-alert">
        <b>Nada aqui está apagado.</b> Estas são sugestões com pontuação e motivo. Um plano só
        executa depois de prévia e confirmação com token — e itens abertos, alterados ou em pasta
        protegida são pulados na hora de executar.
      </Alert>

      <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(206px, 1fr))" }}>
        {disposableReasons.map((r) => {
          const on = reason === r.id;
          return (
            <button
              key={r.id}
              className="card"
              onClick={() => setReason(on ? null : r.id)}
              aria-pressed={on}
              style={{
                padding: "var(--sp-4)",
                textAlign: "left",
                display: "grid",
                gap: 8,
                borderColor: on ? "var(--primary)" : undefined,
                boxShadow: on ? "var(--shadow-md)" : undefined,
              }}
            >
              <div className="row-gap" style={{ justifyContent: "space-between" }}>
                <b className="small">{r.label}</b>
                <span className={`badge ${r.confidence === "verificado" ? "badge--ok" : "badge--warn"}`}>
                  {r.confidence}
                </span>
              </div>
              <div className="small mono" style={{ color: "var(--text)" }}>
                {formatBytes(r.size, 1)}
              </div>
              <Bar value={r.size / disposableReasons[1].size} tone={on ? undefined : "muted"} />
              <div className="row-gap" style={{ justifyContent: "space-between" }}>
                <span className="tiny faint">{formatNumber(r.count)} arquivos</span>
                <span className="tiny faint">{r.hint}</span>
              </div>
            </button>
          );
        })}
      </div>

      <Card>
        <CardHead
          title="Candidatos"
          sub={`${candidates.length} itens · ${formatBytes(totalCandidate)} · ordenados por pontuação de descarte`}
          icon="trash"
          actions={
            <div className="row-gap" style={{ gap: 8 }}>
              <span className="tiny faint">Pontuação mínima</span>
              <input
                type="range"
                min={0}
                max={95}
                step={5}
                value={minScore}
                onChange={(e) => setMinScore(Number(e.target.value))}
                style={{ width: 110, accentColor: "var(--primary)" }}
              />
              <span className="tiny mono" style={{ width: 22 }}>{minScore || "—"}</span>
            </div>
          }
        />
        {candidates.length === 0 ? (
          <Empty
            icon="check-circle"
            title="Nada para sugerir com esses filtros"
            hint="Aumente o limite, limpe o filtro de motivo ou recalcule a análise de duplicatas."
          />
        ) : (
          <FileTable items={candidates} columns={["preview", "name", "size", "category", "lastUse"]} score />
        )}
      </Card>

      <div className="grid grid--2">
        <Card>
          <CardHead title="Como a pontuação é calculada" icon="sparkles" />
          <div className="card__body" style={{ display: "grid", gap: 12 }}>
            {[
              { t: "Duplicata", d: "Hash BLAKE3 idêntico vale mais que hash parcial", w: 0.4 },
              { t: "Tempo parado", d: "Estimativa composta de último uso", w: 0.3 },
              { t: "Tamanho", d: "Quanto maior, mais pesa na pontuação", w: 0.2 },
              { t: "Tipo", d: "Instalador, cache e temporário pesam mais", w: 0.1 },
            ].map((x) => (
              <div key={x.t} style={{ display: "grid", gap: 5 }}>
                <div className="row-gap" style={{ justifyContent: "space-between" }}>
                  <span className="small" style={{ fontWeight: 600 }}>{x.t}</span>
                  <span className="tiny mono faint">peso {Math.round(x.w * 100)}%</span>
                </div>
                <Bar value={x.w * 2.5} tone="muted" />
                <span className="tiny faint">{x.d}</span>
              </div>
            ))}
          </div>
        </Card>

        <Card>
          <CardHead title="O que nunca entra" icon="lock" />
          <div className="card__body">
            <ul className="stack" style={{ listStyle: "none", padding: 0, margin: 0, gap: 10 }}>
              {[
                "Windows, Program Files e pastas do sistema",
                "Raiz de qualquer volume",
                "Perfil do usuário inteiro",
                "A pasta do próprio DiskMind",
                "Arquivo aberto por um programa agora",
                "Item alterado desde a varredura (é pulado na execução)",
              ].map((t) => (
                <li key={t} className="row-gap" style={{ gap: 9, alignItems: "flex-start" }}>
                  <Icon name="ban" size={13} style={{ color: "var(--danger)", flex: "none", marginTop: 3 }} />
                  <span className="small" style={{ color: "var(--text-soft)" }}>{t}</span>
                </li>
              ))}
            </ul>
          </div>
        </Card>
      </div>
    </div>
  );
}
