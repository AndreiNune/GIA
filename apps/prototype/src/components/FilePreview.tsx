import { useEffect, useState } from "react";
import { useStore } from "../lib/store";
import { daysAgo, formatBytes, formatDate, kindMeta } from "../lib/format";
import { Icon } from "./Icons";
import type { FileEntry } from "../data/mock";
import { ConfirmDialog } from "./ConfirmDialog";

/**
 * Prévia lateral de arquivo.
 *
 * Regra do documento (§6): nada é apagado ou movido sem plano visível e
 * confirmação. Por isso os botões daqui NÃO agem direto: eles apenas
 * pré-selecionam o item e abrem o fluxo de plano. A prévia existe para o
 * usuário decidir — e a decisão continua sendo dele.
 */
export function FilePreview() {
  const { preview, closePreview, deferFile, toast, selectMany, go } = useStore();
  const [confirmDelete, setConfirmDelete] = useState(false);

  useEffect(() => {
    if (!preview) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") closePreview();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [preview, closePreview]);

  if (!preview) return null;

  const f = preview;
  const meta = kindMeta[f.kind];

  const addToPlan = () => {
    selectMany([f.id], true);
    toast({
      tone: "ok",
      title: "Adicionado à seleção",
      body: "O item vai para o próximo plano — nada acontece até você confirmar.",
    });
    closePreview();
    go("planos");
  };

  return (
    <>
      <div className="preview-backdrop" onClick={closePreview} />
      <aside className="preview" role="dialog" aria-modal="true" aria-label={`Prévia de ${f.name}`}>
        <header className="preview__head">
          <div
            className="preview__title"
            style={{ display: "flex", gap: 12, alignItems: "flex-start" }}
          >
            <span
              className="list__icon"
              style={{ width: 38, height: 38, background: meta.bg, color: meta.fg }}
            >
              <Icon name={iconFor(f.kind)} size={19} />
            </span>
            <div style={{ minWidth: 0, display: "grid", gap: 4 }}>
              <h2>{f.name}</h2>
              <p>{f.path}</p>
              <div className="row-gap" style={{ marginTop: 4 }}>
                <span className="badge" style={{ background: meta.bg, color: meta.fg, borderColor: "transparent" }}>
                  {meta.label}
                </span>
                <span className="badge badge--neutral">{formatBytes(f.size)}</span>
                <span className={`badge ${f.accuracy === "verificado" ? "badge--ok" : "badge--warn"}`}>
                  {f.accuracy === "verificado" ? "Verificado" : "Estimado"}
                </span>
                {f.protectedPath && (
                  <span className="badge badge--danger">
                    <Icon name="lock" size={11} /> Protegido
                  </span>
                )}
                {f.openNow && (
                  <span className="badge badge--primary">
                    <Icon name="eye" size={11} /> Em uso agora
                  </span>
                )}
              </div>
            </div>
          </div>
          <button className="btn btn--ghost btn--icon" onClick={closePreview} aria-label="Fechar prévia">
            <Icon name="x" size={18} />
          </button>
        </header>

        <div className="preview__body">
          <div className="preview__canvas">
            <PreviewArt file={f} />
          </div>

          <div className="preview__side">
            <section>
              <h3 className="section-title" style={{ marginBottom: 8 }}>
                Detalhes
              </h3>
              <dl className="meta-list">
                <div>
                  <dt>Modificado</dt>
                  <dd>{formatDate(f.modified)}</dd>
                </div>
                <div>
                  <dt>Último uso</dt>
                  <dd>
                    {daysAgo(f.lastUse)}{" "}
                    {f.accuracy === "estimado" && (
                      <span title="Estimativa composta" style={{ color: "var(--warn)" }}>
                        ~
                      </span>
                    )}
                  </dd>
                </div>
                <div>
                  <dt>Volume</dt>
                  <dd className="mono">{f.volume}</dd>
                </div>
                <div>
                  <dt>Categoria</dt>
                  <dd style={{ textTransform: "capitalize" }}>{f.category.replace("-", " ")}</dd>
                </div>
                <div>
                  <dt>Programa dono</dt>
                  <dd>{f.ownerApp ?? "—"}</dd>
                </div>
                {Object.entries(f.meta ?? {}).map(([k, v]) => (
                  <div key={k}>
                    <dt>{k}</dt>
                    <dd>{v}</dd>
                  </div>
                ))}
              </dl>
            </section>

            {f.disposable && (
              <section>
                <h3 className="section-title" style={{ marginBottom: 8 }}>
                  <Icon name="sparkles" size={13} /> Por que é descartável
                  <span className="badge badge--warn right">{f.disposableScore}/100</span>
                </h3>
                <ul className="stack" style={{ listStyle: "none", padding: 0, margin: 0 }}>
                  {f.reasons?.map((r) => (
                    <li
                      key={r}
                      className="small"
                      style={{ display: "flex", gap: 8, color: "var(--text-soft)" }}
                    >
                      <Icon name="check" size={13} style={{ color: "var(--warn)", flex: "none", marginTop: 2 }} />
                      <span>{r}</span>
                    </li>
                  ))}
                </ul>
                <p className="tiny faint" style={{ margin: "8px 0 0" }}>
                  Sugestão sempre explicada. Nada é apagado sozinho.
                </p>
              </section>
            )}

            {f.tags && f.tags.length > 0 && (
              <section>
                <h3 className="section-title" style={{ marginBottom: 8 }}>
                  Marcadores
                </h3>
                <div className="chips">
                  {f.tags.map((t) => (
                    <span key={t} className="chip" style={{ height: 24 }}>
                      {t}
                    </span>
                  ))}
                </div>
              </section>
            )}
          </div>
        </div>

        <footer className="preview__foot">
          <button className="btn btn--quiet" onClick={() => toast({ tone: "info", title: "Abrindo com o app padrão", body: "Prévia completa será aberta fora do DiskMind." })}>
            <Icon name="external" size={14} /> Abrir
          </button>
          <button className="btn btn--ghost" onClick={() => toast({ tone: "info", title: "Pasta destacada", body: "Revelar no Explorador de Arquivos é somente leitura." })}>
            <Icon name="folder" size={14} /> Mostrar na pasta
          </button>
          <button
            className="btn btn--ghost"
            onClick={() => {
              deferFile(f.id);
              toast({ tone: "ok", title: "Mantido por enquanto", body: "O item sai das sugestões de descarte." });
              closePreview();
            }}
          >
            <Icon name="ban" size={14} /> Manter
          </button>
          <div className="grow" />
          <button
            className="btn btn--quiet"
            disabled={!!f.protectedPath}
            onClick={() => {
              selectMany([f.id], true);
              toast({ tone: "info", title: "Adicionado à seleção para mover", body: "Escolha o destino no plano." });
            }}
            title={f.protectedPath ? "Pastas protegidas nunca entram em planos" : undefined}
          >
            <Icon name="arrow-right" size={14} /> Mover…
          </button>
          <button
            className="btn btn--danger"
            disabled={!!f.protectedPath || f.openNow}
            onClick={() => setConfirmDelete(true)}
            title={
              f.protectedPath
                ? "Pasta protegida: nunca entra em planos"
                : f.openNow
                  ? "Arquivo aberto por um programa bloqueia a operação"
                  : undefined
            }
          >
            <Icon name="trash" size={14} /> Apagar…
          </button>
        </footer>
      </aside>

      {confirmDelete && (
        <ConfirmDialog
          tone="danger"
          icon="trash"
          title="Preparar plano de exclusão?"
          subtitle="Este botão não apaga nada agora. Ele monta o plano com prévia, e só depois você confirma."
          confirmLabel="Preparar plano"
          confirmWord="APAGAR"
          onCancel={() => setConfirmDelete(false)}
          onConfirm={() => {
            setConfirmDelete(false);
            addToPlan();
          }}
          bullets={[
            "O arquivo vai para a Lixeira — não é exclusão permanente.",
            "A confirmação gera um token ligado a este plano exato.",
            "Se o arquivo mudar desde a varredura, ele é pulado.",
            f.openNow ? "Atenção: o arquivo está aberto agora e seria pulado." : "O arquivo não está aberto no momento.",
          ]}
        />
      )}
    </>
  );
}

function iconFor(kind: FileEntry["kind"]): Parameters<typeof Icon>[0]["name"] {
  switch (kind) {
    case "imagem":
      return "image";
    case "pdf":
    case "documento":
      return "file-text";
    case "planilha":
      return "grid";
    case "video":
      return "film";
    case "audio":
      return "music";
    case "codigo":
      return "code";
    case "instalador":
      return "download";
    default:
      return "file";
  }
}

/** Desenho da prévia: cada formato tem uma representação fiel e leve. */
function PreviewArt({ file }: { file: FileEntry }) {
  if (file.thumb?.startsWith("photo")) {
    return (
      <div className="shot-grid">
        <img src="/samples/foto-por-do-sol.svg" alt="Prévia da fotografia" />
        <img src="/samples/foto-horizonte.svg" alt="Prévia da fotografia" />
      </div>
    );
  }

  if (file.kind === "imagem") {
    return (
      <div style={{ display: "grid", gap: 10, width: "100%", placeItems: "center" }}>
        <img
          src="/samples/captura.svg"
          alt="Prévia da captura de tela"
          style={{ width: "100%", borderRadius: 8, boxShadow: "var(--shadow-md)" }}
        />
        <span className="tiny faint">Prévia gerada na varredura · miniatura 512 px</span>
      </div>
    );
  }

  if (file.kind === "pdf" || file.kind === "documento" || file.kind === "planilha") {
    return (
      <div className="doc-sheet">
        <div className="doc-sheet__bar doc-sheet__bar--title" />
        <div className="doc-sheet__bar doc-sheet__bar--short doc-sheet__bar--accent" />
        <div style={{ height: 8 }} />
        {file.excerpt?.length ? (
          <div style={{ display: "grid", gap: 6, fontSize: 8.5, lineHeight: 1.45, color: "#3a4d5f" }}>
            {file.excerpt.slice(0, 8).map((line, i) => (
              <div key={i} style={{ fontWeight: i === 0 ? 700 : 400, letterSpacing: i === 0 ? "0.04em" : 0 }}>
                {line}
              </div>
            ))}
          </div>
        ) : (
          <div style={{ display: "grid", gap: 6 }}>
            {Array.from({ length: 12 }).map((_, i) => (
              <div
                key={i}
                className="doc-sheet__bar"
                style={{ width: `${[96, 88, 92, 70, 94, 84, 90, 62, 95, 80, 88, 48][i]}%` }}
              />
            ))}
          </div>
        )}
        <div className="doc-sheet__spacer" />
        <div className="doc-sheet__foot">
          <span />
          <span style={{ width: "12%" }} />
        </div>
      </div>
    );
  }

  if (file.kind === "video") {
    return (
      <div style={{ width: "100%", display: "grid", gap: 10 }}>
        <div
          style={{
            aspectRatio: "16 / 9",
            borderRadius: 10,
            background: "linear-gradient(135deg, #0b2a42, #123c5c 55%, #0a1f30)",
            display: "grid",
            placeItems: "center",
            boxShadow: "var(--shadow-md)",
            position: "relative",
            overflow: "hidden",
          }}
        >
          <div
            style={{
              position: "absolute",
              inset: 0,
              background:
                "radial-gradient(60% 60% at 30% 20%, rgba(74,174,244,0.28), transparent 70%)",
            }}
          />
          <div
            style={{
              width: 52,
              height: 52,
              borderRadius: "50%",
              background: "rgba(255,255,255,0.92)",
              display: "grid",
              placeItems: "center",
              color: "#0d3f63",
              boxShadow: "0 8px 24px rgba(0,0,0,0.35)",
            }}
          >
            <Icon name="play" size={20} />
          </div>
          <div
            style={{
              position: "absolute",
              bottom: 12,
              left: 12,
              right: 12,
              display: "grid",
              gap: 6,
              color: "#dff0ff",
              fontSize: 10,
            }}
          >
            <div style={{ height: 3, borderRadius: 2, background: "rgba(255,255,255,0.25)" }}>
              <div style={{ width: "34%", height: "100%", borderRadius: 2, background: "#7dc9f8" }} />
            </div>
            <div style={{ display: "flex", justifyContent: "space-between" }}>
              <span>24:31</span>
              <span>1:12:44</span>
            </div>
          </div>
        </div>
        <div className="row-gap" style={{ justifyContent: "center" }}>
          <span className="badge badge--neutral">Miniatura extraída do vídeo</span>
          <span className="badge badge--neutral">Sem reprodução no app</span>
        </div>
      </div>
    );
  }

  if (file.kind === "audio") {
    return (
      <div style={{ width: "100%", maxWidth: 340, display: "grid", gap: 14 }}>
        <div
          style={{
            height: 120,
            borderRadius: 10,
            background: "var(--surface-3)",
            display: "flex",
            alignItems: "center",
            gap: 2,
            padding: 12,
            overflow: "hidden",
          }}
        >
          {Array.from({ length: 64 }).map((_, i) => {
            const h = 12 + Math.abs(Math.sin(i * 1.7)) * 84;
            return (
              <span
                key={i}
                style={{
                  flex: 1,
                  height: `${h}%`,
                  borderRadius: 2,
                  background: i < 22 ? "var(--primary)" : "var(--border-strong)",
                }}
              />
            );
          })}
        </div>
        <div className="row-gap" style={{ justifyContent: "space-between" }}>
          <span className="small muted">Forma de onda (amostra)</span>
          <span className="small mono">48 min</span>
        </div>
      </div>
    );
  }

  if (file.kind === "codigo") {
    return (
      <div
        style={{
          width: "100%",
          borderRadius: 10,
          background: "var(--surface-3)",
          border: "1px solid var(--border)",
          padding: 14,
          fontFamily: "var(--font-mono)",
          fontSize: 11.5,
          lineHeight: 1.65,
          color: "var(--text-soft)",
          overflowX: "auto",
        }}
      >
        {file.excerpt?.map((line, i) => (
          <div key={i} style={{ display: "flex", gap: 12, whiteSpace: "pre" }}>
            <span style={{ color: "var(--text-faint)", width: 18, textAlign: "right", flex: "none" }}>
              {i + 1}
            </span>
            <span style={{ color: line.includes("fn ") ? "var(--primary)" : undefined }}>{line}</span>
          </div>
        ))}
      </div>
    );
  }

  // instalador, arquivo compactado, diretório, sistema
  return (
    <div style={{ display: "grid", placeItems: "center", gap: 14, textAlign: "center" }}>
      <div
        style={{
          width: 96,
          height: 112,
          borderRadius: 12,
          background: "var(--surface-3)",
          border: "1px solid var(--border)",
          display: "grid",
          placeItems: "center",
          color: "var(--text-muted)",
          position: "relative",
        }}
      >
        <Icon name={iconFor(file.kind)} size={38} strokeWidth={1.4} />
        <span
          style={{
            position: "absolute",
            bottom: 10,
            fontSize: 9,
            fontFamily: "var(--font-mono)",
            letterSpacing: "0.08em",
            textTransform: "uppercase",
            color: "var(--text-faint)",
          }}
        >
          {file.name.split(".").pop()?.slice(0, 5)}
        </span>
      </div>
      <div style={{ display: "grid", gap: 4 }}>
        <b className="small" style={{ color: "var(--text-soft)" }}>
          Sem prévia visual para este formato
        </b>
        <span className="tiny faint" style={{ maxWidth: "34ch" }}>
          O DiskMind mostra os metadados e o motivo da sugestão. O conteúdo não é aberto sem
          você pedir.
        </span>
      </div>
    </div>
  );
}
