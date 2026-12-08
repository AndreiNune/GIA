import { useMemo, useState } from "react";
import { Card, Bar, Empty } from "../components/ui";
import { Icon } from "../components/Icons";
import { FileTable } from "../components/FileTable";
import { useStore } from "../lib/store";
import { categories, files } from "../data/mock";
import { formatBytes, formatNumber, kindMeta } from "../lib/format";

const TREE = [
  { path: "C:\\", label: "Windows (C:)", depth: 0, size: 393_785_761_792, icon: "hard-drive" as const },
  { path: "C:\\Users", label: "Users", depth: 1, size: 214_402_000_000, icon: "folder" as const },
  { path: "C:\\Users\\andre", label: "andre", depth: 2, size: 168_120_000_000, icon: "folder" as const },
  { path: "C:\\Users\\andre\\Documentos", label: "Documentos", depth: 3, size: 12_940_000_000, icon: "folder" as const },
  { path: "C:\\Users\\andre\\Imagens", label: "Imagens", depth: 3, size: 96_310_000_000, icon: "folder" as const },
  { path: "C:\\Users\\andre\\Downloads", label: "Downloads", depth: 3, size: 31_402_000_000, icon: "folder" as const },
  { path: "C:\\Users\\andre\\Projetos", label: "Projetos", depth: 3, size: 44_200_000_000, icon: "folder" as const },
  { path: "C:\\Program Files (x86)\\Steam", label: "Steam", depth: 1, size: 188_420_000_000, icon: "lock" as const },
  { path: "B:\\", label: "Backup (B:)", depth: 0, size: 798_149_345_280, icon: "hard-drive" as const },
  { path: "B:\\Trabalho", label: "Trabalho", depth: 1, size: 74_120_000_000, icon: "folder" as const },
  { path: "B:\\Cursos", label: "Cursos", depth: 1, size: 61_870_000_000, icon: "folder" as const },
  { path: "B:\\Instaladores", label: "Instaladores", depth: 1, size: 9_610_000_000, icon: "folder" as const },
  { path: "B:\\Backups", label: "Backups", depth: 1, size: 6_420_000_000, icon: "folder" as const },
];

type SortKey = "name" | "size" | "modified";

export function Explorador() {
  const { openPreview, selected, toggleSelected, collection } = useStore();
  const [activePath, setActivePath] = useState("C:\\Users\\andre");
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState<string | null>(null);
  const [mode, setMode] = useState<"lista" | "grade">("lista");
  const [sort, setSort] = useState<SortKey>("size");
  const [onlyDisposable, setOnlyDisposable] = useState(false);

  const items = useMemo(() => {
    let out = collection.filter((f) => {
      if (query) {
        const q = query.toLowerCase();
        if (
          !f.name.toLowerCase().includes(q) &&
          !f.path.toLowerCase().includes(q) &&
          !(f.tags ?? []).some((t) => t.toLowerCase().includes(q))
        )
          return false;
      }
      if (category && f.category !== category) return false;
      if (onlyDisposable && !f.disposable) return false;
      return true;
    });
    out = [...out].sort((a, b) => {
      if (sort === "name") return a.name.localeCompare(b.name, "pt-BR");
      if (sort === "modified") return +new Date(b.modified) - +new Date(a.modified);
      return b.size - a.size;
    });
    return out;
  }, [collection, query, category, onlyDisposable, sort]);

  const totalSize = items.reduce((s, f) => s + f.size, 0);

  return (
    <div className="view view--flush" style={{ display: "flex", flexDirection: "row", gap: 0 }}>
      {/* ------------------------------ árvore ---------------------------- */}
      <aside
        style={{
          width: 246,
          flex: "none",
          borderRight: "1px solid var(--border)",
          background: "var(--surface)",
          display: "flex",
          flexDirection: "column",
          minHeight: 0,
        }}
      >
        <div style={{ padding: "12px 12px 8px", borderBottom: "1px solid var(--divider)" }}>
          <div className="row-gap" style={{ justifyContent: "space-between" }}>
            <span className="tiny" style={{ fontWeight: 700, letterSpacing: "var(--ls-label)", textTransform: "uppercase", color: "var(--text-faint)" }}>
              Árvore
            </span>
            <button className="btn btn--ghost btn--icon btn--sm" aria-label="Recolher tudo">
              <Icon name="minus" size={13} />
            </button>
          </div>
        </div>
        <div style={{ overflow: "auto", padding: "6px 6px 12px", flex: 1 }}>
          {TREE.map((n) => {
            const isActive = activePath === n.path;
            return (
              <button
                key={n.path}
                onClick={() => setActivePath(n.path)}
                className="nav-item"
                aria-current={isActive ? "page" : undefined}
                style={{
                  paddingLeft: 8 + n.depth * 12,
                  gap: 7,
                  paddingTop: 5,
                  paddingBottom: 5,
                  fontSize: "var(--fs-xs)",
                }}
              >
                <span className="nav-item__icon">
                  <Icon name={n.icon} size={13} />
                </span>
                <span className="nav-item__text">{n.label}</span>
                <span className="tiny faint nowrap mono">{formatBytes(n.size, 0)}</span>
              </button>
            );
          })}
        </div>
        <div style={{ borderTop: "1px solid var(--divider)", padding: 12 }}>
          <div className="tiny faint" style={{ marginBottom: 6 }}>Breadcrumb fixo</div>
          <div className="mono tiny" style={{ color: "var(--text-muted)", overflowWrap: "anywhere" }}>
            {activePath}
          </div>
        </div>
      </aside>

      {/* ----------------------------- conteúdo -------------------------- */}
      <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", minHeight: 0 }}>
        <div style={{ padding: "var(--sp-5) var(--sp-5) var(--sp-4)", display: "grid", gap: "var(--sp-4)" }}>
          <div className="page-head">
            <div className="page-head__text">
              <p className="eyebrow">Explorador</p>
              <h1 className="page-title" style={{ fontSize: "var(--fs-xl)" }}>
                {activePath}
              </h1>
              <p className="page-sub">
                {formatNumber(items.length)} itens · {formatBytes(totalSize)} · clique em qualquer
                linha para ver a prévia antes de decidir
              </p>
            </div>
            <div className="page-head__actions">
              <div className="btn-group" role="group" aria-label="Modo de exibição">
                <button className="btn" aria-pressed={mode === "lista"} onClick={() => setMode("lista")}>
                  <Icon name="list" size={14} /> Lista
                </button>
                <button className="btn" aria-pressed={mode === "grade"} onClick={() => setMode("grade")}>
                  <Icon name="grid" size={14} /> Grade
                </button>
              </div>
              <button className="btn btn--quiet">
                <Icon name="filter" size={14} /> Filtros
              </button>
            </div>
          </div>

          <div className="row-gap" style={{ gap: 10 }}>
            <div className="search" style={{ width: 300 }}>
              <span className="search__icon">
                <Icon name="search" size={14} />
              </span>
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Filtrar nesta pasta…"
                aria-label="Filtrar arquivos"
              />
            </div>
            <div className="chips">
              <button className="chip" aria-pressed={category === null} onClick={() => setCategory(null)}>
                Todas
              </button>
              {categories.slice(0, 5).map((c) => (
                <button
                  key={c.id}
                  className="chip"
                  aria-pressed={category === c.id}
                  onClick={() => setCategory(category === c.id ? null : c.id)}
                >
                  <span className="swatch" style={{ background: c.color }} />
                  {c.name}
                </button>
              ))}
              <button
                className="chip"
                aria-pressed={onlyDisposable}
                onClick={() => setOnlyDisposable((v) => !v)}
              >
                <Icon name="trash" size={12} /> Só descartáveis
              </button>
            </div>
            <div className="right row-gap" style={{ gap: 6 }}>
              <span className="tiny faint">Ordenar</span>
              <select className="select" value={sort} onChange={(e) => setSort(e.target.value as SortKey)} style={{ height: 28, fontSize: "var(--fs-xs)" }}>
                <option value="size">Tamanho</option>
                <option value="modified">Modificado</option>
                <option value="name">Nome</option>
              </select>
            </div>
          </div>
        </div>

        <div style={{ flex: 1, overflow: "auto", padding: "0 var(--sp-5) var(--sp-5)", minHeight: 0 }}>
          {selected.size > 0 && (
            <div
              className="card"
              style={{
                marginBottom: "var(--sp-3)",
                padding: "10px 14px",
                display: "flex",
                alignItems: "center",
                gap: 12,
                borderColor: "var(--primary-border)",
                background: "var(--primary-soft)",
              }}
            >
              <Icon name="check-circle" size={16} style={{ color: "var(--primary)" }} />
              <b className="small">{selected.size} selecionado(s)</b>
              <span className="tiny muted">
                {formatBytes(
                  files.filter((f) => selected.has(f.id)).reduce((s, f) => s + f.size, 0),
                )}{" "}
                no total
              </span>
              <div className="right row-gap">
                <button className="btn btn--sm btn--quiet">
                  <Icon name="arrow-right" size={13} /> Mover para…
                </button>
                <button className="btn btn--sm btn--danger">
                  <Icon name="trash" size={13} /> Preparar exclusão
                </button>
              </div>
            </div>
          )}

          {items.length === 0 ? (
            <Card>
              <Empty
                title="Nenhum arquivo corresponde ao filtro"
                hint="Ajuste a busca ou limpe os filtros de categoria para ver todos os itens desta pasta."
              />
            </Card>
          ) : mode === "lista" ? (
            <Card flat style={{ overflow: "hidden" }}>
              <FileTable items={items} score={onlyDisposable} columns={["preview", "name", "size", "category", "owner", "lastUse"]} />
            </Card>
          ) : (
            <div
              style={{
                display: "grid",
                gridTemplateColumns: "repeat(auto-fill, minmax(178px, 1fr))",
                gap: "var(--sp-3)",
              }}
            >
              {items.map((f) => {
                const isSel = selected.has(f.id);
                const meta = kindMeta[f.kind];
                return (
                  <div
                    key={f.id}
                    className="card"
                    style={{
                      overflow: "hidden",
                      borderColor: isSel ? "var(--primary)" : undefined,
                      boxShadow: isSel ? "var(--shadow-md)" : undefined,
                      display: "flex",
                      flexDirection: "column",
                    }}
                  >
                    <button
                      onClick={() => openPreview(f)}
                      style={{
                        position: "relative",
                        aspectRatio: "4 / 3",
                        background: meta.bg,
                        display: "grid",
                        placeItems: "center",
                        borderBottom: "1px solid var(--divider)",
                        overflow: "hidden",
                      }}
                      aria-label={`Prévia de ${f.name}`}
                    >
                      {f.kind === "imagem" ? (
                        <img
                          src={`/samples/${f.thumb === "photo-1" ? "foto-por-do-sol" : f.thumb === "photo-2" ? "foto-horizonte" : "captura"}.svg`}
                          alt=""
                          style={{ width: "100%", height: "100%", objectFit: "cover" }}
                        />
                      ) : (
                        <Icon name={f.kind === "pdf" || f.kind === "documento" ? "file-text" : f.kind === "video" ? "film" : f.kind === "audio" ? "music" : f.kind === "codigo" ? "code" : f.kind === "planilha" ? "grid" : "file"} size={34} strokeWidth={1.3} style={{ color: meta.fg }} />
                      )}
                      <span
                        className="badge"
                        style={{
                          position: "absolute",
                          left: 8,
                          bottom: 8,
                          background: "rgba(255,255,255,0.92)",
                          color: meta.fg,
                          borderColor: "transparent",
                          fontSize: 9.5,
                        }}
                      >
                        {meta.label}
                      </span>
                      {f.disposable && (
                        <span
                          className="badge badge--warn"
                          style={{ position: "absolute", right: 8, top: 8, fontSize: 9.5 }}
                        >
                          {f.disposableScore}
                        </span>
                      )}
                    </button>
                    <div style={{ padding: "9px 10px", display: "grid", gap: 3, flex: 1 }}>
                      <div className="row-gap" style={{ gap: 6, alignItems: "flex-start" }}>
                        <button
                          className="check"
                          data-checked={isSel}
                          aria-label="Selecionar"
                          onClick={() => toggleSelected(f.id)}
                          style={{ width: 14, height: 14, marginTop: 2 }}
                        >
                          {isSel && <Icon name="check" size={9} strokeWidth={3} />}
                        </button>
                        <b
                          className="small"
                          style={{
                            overflow: "hidden",
                            textOverflow: "ellipsis",
                            whiteSpace: "nowrap",
                            minWidth: 0,
                          }}
                          title={f.name}
                        >
                          {f.name}
                        </b>
                      </div>
                      <div className="tiny faint mono">{formatBytes(f.size)}</div>
                      <Bar value={Math.min(1, f.size / 10_000_000_000)} />
                    </div>
                  </div>
                );
              })}
            </div>
          )}
        </div>

        <div
          style={{
            borderTop: "1px solid var(--border)",
            background: "var(--surface)",
            padding: "8px var(--sp-5)",
            display: "flex",
            alignItems: "center",
            gap: 14,
            fontSize: "var(--fs-2xs)",
            color: "var(--text-muted)",
            flex: "none",
          }}
        >
          <span className="row-gap" style={{ gap: 5 }}>
            <Icon name="file" size={11} /> {formatNumber(items.length)} itens
          </span>
          <span className="row-gap" style={{ gap: 5 }}>
            <Icon name="database" size={11} /> {formatBytes(totalSize)}
          </span>
          <span className="row-gap" style={{ gap: 5 }}>
            <Icon name="hash" size={11} /> ordenado por {sort === "size" ? "tamanho" : sort === "name" ? "nome" : "modificação"}
          </span>
          <span className="right row-gap" style={{ gap: 5 }}>
            <Icon name="info" size={11} /> Miniaturas geradas na varredura, sem abrir os arquivos
          </span>
        </div>
      </div>

    </div>
  );
}
