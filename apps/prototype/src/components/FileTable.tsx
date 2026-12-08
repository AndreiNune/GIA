import { Icon, type IconName } from "./Icons";
import { useStore } from "../lib/store";
import { daysAgo, formatBytes, formatDateShort, kindMeta } from "../lib/format";
import type { FileEntry } from "../data/mock";

export type Column = "preview" | "name" | "size" | "category" | "modified" | "lastUse" | "owner" | "score";

const iconByKind: Record<FileEntry["kind"], IconName> = {
  imagem: "image",
  pdf: "file-text",
  documento: "file-text",
  planilha: "grid",
  video: "film",
  audio: "music",
  arquivo: "file",
  codigo: "code",
  instalador: "download",
};

/**
 * Miniatura da coluna de prévia. É o primeiro passo do fluxo de decisão:
 * ver o conteúdo, abrir a prévia, decidir. Por isso a miniatura é clicável
 * e tem afordância de "abrir prévia" no hover.
 */
export function Thumb({
  file,
  size = 30,
  onOpen,
}: {
  file: FileEntry;
  size?: number;
  onOpen?: () => void;
}) {
  const meta = kindMeta[file.kind];
  const dim = { width: size, height: size };

  let inner: React.ReactNode;
  if (file.thumb?.startsWith("photo")) {
    inner = <img src={`/samples/${file.thumb === "photo-1" ? "foto-por-do-sol" : "foto-horizonte"}.svg`} alt="" className="thumb" style={dim} />;
  } else if (file.kind === "imagem") {
    inner = <img src="/samples/captura.svg" alt="" className="thumb" style={dim} />;
  } else {
    inner = (
      <span
        className="thumb"
        style={{
          ...dim,
          display: "grid",
          placeItems: "center",
          background: meta.bg,
          color: meta.fg,
          borderColor: "transparent",
        }}
      >
        <Icon name={iconByKind[file.kind]} size={size * 0.52} strokeWidth={1.7} />
      </span>
    );
  }

  return (
    <button
      onClick={(e) => {
        e.stopPropagation();
        onOpen?.();
      }}
      title="Abrir prévia"
      aria-label={`Prévia de ${file.name}`}
      style={{
        position: "relative",
        display: "grid",
        placeItems: "center",
        padding: 0,
        borderRadius: 6,
        flex: "none",
      }}
    >
      {inner}
      <span
        aria-hidden="true"
        style={{
          position: "absolute",
          inset: 0,
          borderRadius: 6,
          background: "rgba(8,20,32,0.55)",
          color: "#fff",
          display: "grid",
          placeItems: "center",
          opacity: 0,
          transition: "opacity var(--dur-fast) var(--ease)",
        }}
        className="thumb-hover"
      >
        <Icon name="maximize" size={size * 0.4} />
      </span>
    </button>
  );
}

export function FileTable({
  items,
  columns = ["preview", "name", "size", "category", "modified", "lastUse"],
  selectable = true,
  score = false,
  colors,
}: {
  items: FileEntry[];
  columns?: Column[];
  selectable?: boolean;
  score?: boolean;
  /** cores dos assuntos escolhidas pelo usuário */
  colors?: Record<string, string>;
}) {
  const { openPreview, selected, toggleSelected, selectMany } = useStore();
  const allOn = items.length > 0 && items.every((i) => selected.has(i.id));

  return (
    <div className="table-wrap">
      <table className="table table--clickable">
        <thead>
          <tr>
            {selectable && (
              <th style={{ width: 34 }}>
                <button
                  className="check"
                  data-checked={allOn}
                  aria-label="Selecionar todos"
                  onClick={() => selectMany(items.map((i) => i.id), !allOn)}
                >
                  {allOn && <Icon name="check" size={11} strokeWidth={3} />}
                </button>
              </th>
            )}
            {columns.includes("preview") && <th style={{ width: 38 }} />}
            {columns.includes("name") && <th>Arquivo</th>}
            {columns.includes("size") && <th className="is-num">Tamanho</th>}
            {columns.includes("category") && <th>Categoria</th>}
            {columns.includes("owner") && <th>Programa dono</th>}
            {columns.includes("modified") && <th>Modificado</th>}
            {columns.includes("lastUse") && <th>Último uso</th>}
            {score && <th className="is-num">Descarte</th>}
            <th style={{ width: 40 }} />
          </tr>
        </thead>
        <tbody>
          {items.map((f) => {
            const isSel = selected.has(f.id);
            return (
              <tr
                key={f.id}
                data-selected={isSel}
                onClick={() => openPreview(f)}
                aria-label={`Abrir prévia de ${f.name}`}
              >
                {selectable && (
                  <td onClick={(e) => e.stopPropagation()}>
                    <button
                      className="check"
                      data-checked={isSel}
                      aria-label={isSel ? "Remover da seleção" : "Adicionar à seleção"}
                      onClick={() => toggleSelected(f.id)}
                    >
                      {isSel && <Icon name="check" size={11} strokeWidth={3} />}
                    </button>
                  </td>
                )}
                {columns.includes("preview") && (
                  <td>
                    <Thumb file={f} onOpen={() => openPreview(f)} />
                  </td>
                )}
                {columns.includes("name") && (
                  <td>
                    <div className="table__file">
                      <div className="table__file-name">
                        <b>{f.name}</b>
                        <small>
                          {f.path.split("\\").slice(0, -1).join("\\") || f.path}
                        </small>
                      </div>
                      {f.protectedPath && (
                        <span className="badge badge--danger" title="Pasta protegida">
                          <Icon name="lock" size={10} /> protegido
                        </span>
                      )}
                      {f.openNow && (
                        <span className="badge badge--primary" title="Aberto agora">
                          <Icon name="eye" size={10} /> em uso
                        </span>
                      )}
                    </div>
                  </td>
                )}
                {columns.includes("size") && (
                  <td className="is-num mono" style={{ color: "var(--text)" }}>
                    {formatBytes(f.size)}
                  </td>
                )}
                {columns.includes("category") && (
                  <td>
                    <span
                      className="badge"
                      style={{
                        textTransform: "capitalize",
                        borderColor: "transparent",
                        background: colors?.[f.category] ? `${colors[f.category]}1f` : "var(--surface-3)",
                        color: colors?.[f.category] ?? "var(--text-muted)",
                      }}
                    >
                      {f.category.replace("-", " ")}
                    </span>
                  </td>
                )}
                {columns.includes("owner") && (
                  <td className="table__dim">{f.ownerApp ?? "—"}</td>
                )}
                {columns.includes("modified") && (
                  <td className="table__dim mono">{formatDateShort(f.modified)}</td>
                )}
                {columns.includes("lastUse") && (
                  <td className="table__dim">
                    <span className="row-gap" style={{ gap: 5 }}>
                      {daysAgo(f.lastUse)}
                      {f.accuracy === "estimado" && (
                        <span
                          title="Estimado — o Windows desliga o registro de último acesso"
                          style={{ color: "var(--warn)", fontSize: 11 }}
                        >
                          ~
                        </span>
                      )}
                    </span>
                  </td>
                )}
                {score && (
                  <td className="is-num">
                    {f.disposableScore !== undefined ? (
                      <span
                        className="badge"
                        style={{
                          background:
                            f.disposableScore > 80
                              ? "var(--danger-soft)"
                              : f.disposableScore > 60
                                ? "var(--warn-soft)"
                                : "var(--surface-2)",
                          color:
                            f.disposableScore > 80
                              ? "var(--danger)"
                              : f.disposableScore > 60
                                ? "var(--warn)"
                                : "var(--text-muted)",
                          borderColor: "transparent",
                        }}
                      >
                        {f.disposableScore}
                      </span>
                    ) : (
                      <span className="faint">—</span>
                    )}
                  </td>
                )}
                <td onClick={(e) => e.stopPropagation()}>
                  <button
                    className="btn btn--ghost btn--icon btn--sm"
                    aria-label="Mais ações"
                    onClick={() => openPreview(f)}
                  >
                    <Icon name="more" size={15} />
                  </button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
      <style>{`.thumb-hover { opacity: 0 !important; } tr:hover .thumb-hover, button:hover > .thumb-hover { opacity: 1 !important; }`}</style>
    </div>
  );
}
