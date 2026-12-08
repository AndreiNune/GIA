import { useMemo, useState } from "react";
import { Card, CardHead, Bar, Alert, Empty } from "../components/ui";
import { Icon } from "../components/Icons";
import { FileTable } from "../components/FileTable";
import { useStore } from "../lib/store";
import { useAppearance } from "../lib/appearance";
import { categoriasComCor } from "../lib/categorias";
import { disposableReasons, files } from "../data/mock";
import { formatBytes, formatNumber } from "../lib/format";

const CHAVE_INSTALADORES = "guilume.limpeza.instaladores.v1";

/** Motivos em linguagem de uso, sem termos técnicos. */
const MOTIVOS: Record<string, { label: string; hint: string }> = {
  dup: { label: "Cópias repetidas", hint: "conteúdo idêntico" },
  stale: { label: "Sem uso há mais de 2 anos", hint: "estimativa pelo tempo" },
  installers: { label: "Sobras de instalação", hint: "o programa já está em versão nova" },
  rebuild: { label: "Pastas que se recriam", hint: "baixadas de novo quando precisar" },
  downloads: { label: "Downloads esquecidos", hint: "baixados e nunca reabertos" },
};

export function Limpeza() {
  const { selected, clearSelected, addPlan, go, toast, deferred } = useStore();
  const { categoryColors } = useAppearance();
  const [reason, setReason] = useState<string | null>(null);
  const [minScore, setMinScore] = useState(0);

  const cores = Object.fromEntries(categoriasComCor(categoryColors).map((c) => [c.id, c.color]));

  // Instaladores ficam **fora** da lista por padrão. Foi escolha de quem usa:
  // um `setup.exe` guardado numa pasta qualquer é decisão da pessoa, não sobra
  // do sistema, e sugestão errada ensina a desconfiar de todas as outras.
  // O que sai da lista não sai do computador: continua no inventário, e um
  // clique traz de volta.
  const [mostrarInstaladores, setMostrarInstaladores] = useState(() => {
    try {
      return localStorage.getItem(CHAVE_INSTALADORES) === "1";
    } catch {
      return false;
    }
  });

  const alternarInstaladores = () => {
    setMostrarInstaladores((antes) => {
      try {
        localStorage.setItem(CHAVE_INSTALADORES, antes ? "0" : "1");
      } catch {
        /* preferência não gravada: não é motivo para quebrar a tela */
      }
      return !antes;
    });
  };

  const candidatos = useMemo(
    () =>
      files
        .filter((f) => f.disposable && !deferred.has(f.id))
        .filter((f) => (minScore ? (f.disposableScore ?? 0) >= minScore : true)),
    [deferred, minScore],
  );

  const ocultos = useMemo(
    () =>
      mostrarInstaladores
        ? []
        : candidatos.filter((f) => f.kind === "instalador"),
    [candidatos, mostrarInstaladores],
  );

  const candidates = useMemo(
    () =>
      (mostrarInstaladores
        ? candidatos
        : candidatos.filter((f) => f.kind !== "instalador")
      ).sort((a, b) => (b.disposableScore ?? 0) - (a.disposableScore ?? 0)),
    [candidatos, mostrarInstaladores],
  );

  const selectedFiles = files.filter((f) => selected.has(f.id));
  const totalCandidate = candidates.reduce((s, f) => s + f.size, 0);

  const preparePlan = () => {
    const usable = selectedFiles.filter((f) => !f.protectedPath && !f.openNow);
    if (usable.length === 0) {
      toast({
        tone: "warn",
        title: "Nada pode entrar agora",
        body: "Os arquivos escolhidos estão protegidos ou abertos em outro programa.",
      });
      return;
    }
    addPlan({
      name: `Limpeza — ${usable.length} ${usable.length === 1 ? "arquivo" : "arquivos"}`,
      status: "aguardando",
      items: usable.map((f) => ({ fileId: f.id, action: "apagar" as const })),
      freedOrMoved: usable.reduce((s, f) => s + f.size, 0),
      volumes: [...new Set(usable.map((f) => f.volume))],
      conflicts: [],
      warnings: ["Os arquivos vão para a Lixeira. Você confirma antes de qualquer coisa."],
      origin: "humano" as const,
      secondConfirm: usable.reduce((s, f) => s + f.size, 0) > 5_000_000_000,
    });
    clearSelected();
    toast({ tone: "ok", title: "Preparado", body: "Nada foi apagado. Veja a lista e confirme." });
    go("organizar");
  };

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Limpeza</p>
          <h1 className="page-title">O que provavelmente pode sair</h1>
          <p className="page-sub">
            Cada sugestão vem com o motivo escrito. O Guilume não decide por você: ele mostra, você
            confere e confirma.
          </p>
        </div>
        <div className="page-head__actions">
          <button
            className="btn btn--quiet"
            onClick={() =>
              toast({ tone: "info", title: "Sugestões atualizadas", body: "As cópias repetidas foram conferidas pelo conteúdo." })
            }
          >
            <Icon name="refresh" size={14} /> Atualizar sugestões
          </button>
          <button className="btn btn--primary" disabled={selected.size === 0} onClick={preparePlan}>
            <Icon name="plan" size={14} /> Preparar limpeza ({selected.size})
          </button>
        </div>
      </div>

      <Alert tone="warn" icon="shield">
        <b>Nada aqui está apagado.</b> Estas são sugestões. Uma limpeza só acontece depois que você vê
        a lista e confirma — e os arquivos sempre vão para a Lixeira.
      </Alert>

      <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(206px, 1fr))" }}>
        {disposableReasons.map((r) => {
          const on = reason === r.id;
          const m = MOTIVOS[r.id] ?? { label: r.label, hint: r.hint };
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
                <b className="small">{m.label}</b>
                <span className={`badge ${r.confidence === "verificado" ? "badge--ok" : "badge--warn"}`}>
                  {r.confidence === "verificado" ? "confirmado" : "estimado"}
                </span>
              </div>
              <div className="small mono" style={{ color: "var(--text)" }}>
                {formatBytes(r.size, 1)}
              </div>
              <Bar value={r.size / disposableReasons[1].size} tone={on ? undefined : "muted"} />
              <div className="row-gap" style={{ justifyContent: "space-between" }}>
                <span className="tiny faint">{formatNumber(r.count)} arquivos</span>
                <span className="tiny faint">{m.hint}</span>
              </div>
            </button>
          );
        })}
      </div>

      <Card>
        <CardHead
          title="Sugestões"
          sub={`${candidates.length} arquivos · ${formatBytes(totalCandidate)} · os mais evidentes primeiro`}
          icon="trash"
          actions={
            <div className="row-gap" style={{ gap: 8 }}>
              <span className="tiny faint">Mostrar a partir de</span>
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
        {ocultos.length > 0 && (
          <div
            className="row-gap"
            style={{
              gap: 10,
              padding: "10px var(--sp-4)",
              borderBottom: "1px solid var(--border)",
            }}
          >
            <Icon name="info" size={14} style={{ color: "var(--text-faint)" }} />
            <span className="tiny muted" style={{ flex: 1 }}>
              {ocultos.length === 1
                ? "1 instalador ficou de fora desta lista"
                : `${ocultos.length} instaladores ficaram de fora desta lista`}
              . Programa guardado numa pasta é escolha sua, não sobra do sistema.
            </span>
            <button className="btn btn--sm btn--quiet" onClick={alternarInstaladores}>
              <Icon name="eye" size={13} /> Mostrar mesmo assim
            </button>
          </div>
        )}
        {mostrarInstaladores && (
          <div
            className="row-gap"
            style={{
              gap: 10,
              padding: "10px var(--sp-4)",
              borderBottom: "1px solid var(--border)",
            }}
          >
            <Icon name="eye" size={14} style={{ color: "var(--text-faint)" }} />
            <span className="tiny muted" style={{ flex: 1 }}>
              Os instaladores estão aparecendo. Eles continuam sendo escolha sua.
            </span>
            <button className="btn btn--sm btn--quiet" onClick={alternarInstaladores}>
              <Icon name="x" size={13} /> Esconder de novo
            </button>
          </div>
        )}
        {candidates.length === 0 ? (
          <Empty
            icon="check-circle"
            title="Nada para sugerir com esses filtros"
            hint="Diminua o limite ou toque em Atualizar sugestões."
          />
        ) : (
          <FileTable
            items={candidates}
            columns={["preview", "name", "size", "category", "lastUse"]}
            score
            colors={cores}
          />
        )}
      </Card>

      <div className="grid grid--2">
        <Card>
          <CardHead title="Como o Guilume escolhe o que sugerir" icon="sparkles" />
          <div className="card__body" style={{ display: "grid", gap: 14 }}>
            {[
              { t: "É uma cópia?", d: "Arquivos com o mesmo conteúdo pesam mais na sugestão." },
              { t: "Está parado há muito tempo?", d: "O tempo sem uso é uma estimativa." },
              { t: "É grande?", d: "Quanto mais espaço libera, mais aparece." },
              { t: "Que tipo é?", d: "Sobras de instalação e pastas que se recriam pesam mais." },
            ].map((x) => (
              <div key={x.t} className="row-gap" style={{ alignItems: "flex-start", gap: 9 }}>
                <Icon name="check" size={12} style={{ color: "var(--primary)", flex: "none", marginTop: 4 }} />
                <div>
                  <div className="small" style={{ fontWeight: 600 }}>{x.t}</div>
                  <div className="tiny muted">{x.d}</div>
                </div>
              </div>
            ))}
          </div>
        </Card>

        <Card>
          <CardHead title="O que nunca entra" icon="lock" />
          <div className="card__body">
            <ul className="stack" style={{ listStyle: "none", padding: 0, margin: 0, gap: 10 }}>
              {[
                "Pastas do sistema e Programas",
                "A raiz de qualquer disco",
                "Sua pasta de usuário inteira",
                "A pasta do próprio Guilume",
                "Arquivo aberto em outro programa agora",
                "Arquivo que mudou depois da busca",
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
