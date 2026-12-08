import { useMemo, useState } from "react";
import { Card, Bar, Empty } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { FileTable } from "../components/FileTable";
import { useStore } from "../lib/store";
import { useAppearance } from "../lib/appearance";
import { categoriasComCor } from "../lib/categorias";
import { formatBytes, formatNumber, kindMeta } from "../lib/format";

const PASTAS = [
  { path: "C:\\", label: "Windows (C:)", depth: 0, size: 393_785_761_792, icon: "hard-drive" as IconName },
  { path: "C:\\Users", label: "Usuários", depth: 1, size: 214_402_000_000, icon: "folder" as IconName },
  { path: "C:\\Users\\andre", label: "andre", depth: 2, size: 168_120_000_000, icon: "folder" as IconName },
  { path: "C:\\Users\\andre\\Documentos", label: "Documentos", depth: 3, size: 12_940_000_000, icon: "folder" as IconName },
  { path: "C:\\Users\\andre\\Imagens", label: "Imagens", depth: 3, size: 96_310_000_000, icon: "folder" as IconName },
  { path: "C:\\Users\\andre\\Downloads", label: "Downloads", depth: 3, size: 31_402_000_000, icon: "folder" as IconName },
  { path: "C:\\Users\\andre\\Projetos", label: "Projetos", depth: 3, size: 44_200_000_000, icon: "folder" as IconName },
  { path: "C:\\Program Files (x86)\\Steam", label: "Steam (protegida)", depth: 1, size: 188_420_000_000, icon: "lock" as IconName },
  { path: "B:\\", label: "Backup (B:)", depth: 0, size: 798_149_345_280, icon: "hard-drive" as IconName },
  { path: "B:\\Trabalho", label: "Trabalho", depth: 1, size: 74_120_000_000, icon: "folder" as IconName },
  { path: "B:\\Cursos", label: "Cursos", depth: 1, size: 61_870_000_000, icon: "folder" as IconName },
  { path: "B:\\Instaladores", label: "Instaladores", depth: 1, size: 9_610_000_000, icon: "folder" as IconName },
  { path: "B:\\Backups", label: "Backups", depth: 1, size: 6_420_000_000, icon: "folder" as IconName },
];

type SortKey = "name" | "size" | "modified";

export function Arquivos() {
  const { openPreview, selected, toggleSelected, collection, toast, go, addPlan, clearSelected } = useStore();
  const { categoryColors } = useAppearance();
  const [activePath, setActivePath] = useState("C:\\Users\\andre");
  const [query, setQuery] = useState("");
  const [assunto, setAssunto] = useState<string | null>(null);
  const [mode, setMode] = useState<"lista" | "grade">("lista");
  const [sort, setSort] = useState<SortKey>("size");
  const [onlyDisposable, setOnlyDisposable] = useState(false);
  const [sóImagem, setSoImagem] = useState(false);

  const assuntos = categoriasComCor(categoryColors);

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
      if (assunto && f.category !== assunto) return false;
      if (onlyDisposable && !f.disposable) return false;
      if (sóImagem && f.kind !== "imagem") return false;
      return true;
    });
    out = [...out].sort((a, b) => {
      if (sort === "name") return a.name.localeCompare(b.name, "pt-BR");
      if (sort === "modified") return +new Date(b.modified) - +new Date(a.modified);
      return b.size - a.size;
    });
    return out;
  }, [collection, query, assunto, onlyDisposable, sóImagem, sort]);

  const totalSize = items.reduce((s, f) => s + f.size, 0);

  const preparar = () => {
    const escolhidos = collection.filter((f) => selected.has(f.id));
    const usaveis = escolhidos.filter((f) => !f.protectedPath && !f.openNow);
    if (usaveis.length === 0) {
      toast({
        tone: "warn",
        title: "Nada pode entrar agora",
        body: "Os arquivos escolhidos estão protegidos ou abertos em outro programa.",
      });
      return;
    }
    addPlan({
      name: `Organizar ${usaveis.length} ${usaveis.length === 1 ? "arquivo" : "arquivos"}`,
      status: "aguardando",
      items: usaveis.map((f) => ({ fileId: f.id, action: "apagar" as const })),
      freedOrMoved: usaveis.reduce((s, f) => s + f.size, 0),
      volumes: [...new Set(usaveis.map((f) => f.volume))],
      conflicts: [],
      warnings: ["Os arquivos vão para a Lixeira. Você confirma antes."],
      origin: "humano" as const,
      secondConfirm: usaveis.reduce((s, f) => s + f.size, 0) > 5_000_000_000,
    });
    clearSelected();
    toast({ tone: "ok", title: "Preparado", body: "Veja a lista e confirme quando quiser." });
    go("organizar");
  };

  return (
    <div className="view view--flush" style={{ display: "flex", flexDirection: "row", gap: 0 }}>
      <aside className="files-tree">
        <div className="files-tree__head">
          <span className="tiny" style={{ fontWeight: 700, letterSpacing: "var(--ls-label)", textTransform: "uppercase", color: "var(--text-faint)" }}>
            Pastas
          </span>
        </div>
        <div className="files-tree__scroll">
          {PASTAS.map((n) => {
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
        <div className="files-tree__foot">
          <div className="tiny faint">Você está em</div>
          <div className="mono tiny" style={{ color: "var(--text-muted)", overflowWrap: "anywhere" }}>
            {activePath}
          </div>
        </div>
      </aside>

      <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", minHeight: 0 }}>
        <div style={{ padding: "var(--sp-5) var(--sp-5) var(--sp-4)", display: "grid", gap: "var(--sp-4)" }}>
          <div className="page-head">
            <div className="page-head__text">
              <p className="eyebrow">Arquivos</p>
              <h1 className="page-title" style={{ fontSize: "var(--fs-xl)" }}>
                {activePath}
              </h1>
              <p className="page-sub">
                {formatNumber(items.length)} arquivos · {formatBytes(totalSize)} · toque em qualquer
                linha para ver o conteúdo antes de decidir
              </p>
            </div>
            <div className="page-head__actions">
              <div className="btn-group" role="group" aria-label="Como mostrar">
                <button className="btn" aria-pressed={mode === "lista"} onClick={() => setMode("lista")}>
                  <Icon name="list" size={14} /> Lista
                </button>
                <button className="btn" aria-pressed={mode === "grade"} onClick={() => setMode("grade")}>
                  <Icon name="grid" size={14} /> Miniaturas
                </button>
              </div>
            </div>
          </div>

          <div className="row-gap" style={{ gap: 10 }}>
            <div className="search" style={{ width: 280 }}>
              <span className="search__icon">
                <Icon name="search" size={14} />
              </span>
              <input
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                placeholder="Filtrar nesta pasta"
                aria-label="Filtrar arquivos"
              />
            </div>
            <div className="chips">
              <button className="chip" aria-pressed={assunto === null} onClick={() => setAssunto(null)}>
                Tudo
              </button>
              {assuntos.slice(0, 5).map((c) => (
                <button
                  key={c.id}
                  className="chip"
                  aria-pressed={assunto === c.id}
                  onClick={() => setAssunto(assunto === c.id ? null : c.id)}
                >
                  <span className="swatch" style={{ background: c.color }} />
                  {c.name}
                </button>
              ))}
              <button className="chip" aria-pressed={sóImagem} onClick={() => setSoImagem((v) => !v)}>
                <Icon name="image" size={12} /> Só fotos
              </button>
              <button className="chip" aria-pressed={onlyDisposable} onClick={() => setOnlyDisposable((v) => !v)}>
                <Icon name="trash" size={12} /> Só o que pode sair
              </button>
            </div>
            <div className="right row-gap" style={{ gap: 6 }}>
              <span className="tiny faint">Ordenar por</span>
              <select
                className="select"
                value={sort}
                onChange={(e) => setSort(e.target.value as SortKey)}
                style={{ height: 28, fontSize: "var(--fs-xs)" }}
              >
                <option value="size">Tamanho</option>
                <option value="modified">Mais recentes</option>
                <option value="name">Nome</option>
              </select>
            </div>
          </div>
        </div>

        <div style={{ flex: 1, overflow: "auto", padding: "0 var(--sp-5) var(--sp-5)", minHeight: 0 }}>
          {selected.size > 0 && (
            <div className="selection-bar">
              <Icon name="check-circle" size={16} style={{ color: "var(--primary)" }} />
              <b className="small">{selected.size} escolhido(s)</b>
              <span className="tiny muted">
                {formatBytes(
                  collection.filter((f) => selected.has(f.id)).reduce((s, f) => s + f.size, 0),
                )}{" "}
                no total
              </span>
              <div className="right row-gap">
                <button
                  className="btn btn--sm btn--quiet"
                  onClick={() => toast({ tone: "info", title: "Escolha a pasta de destino", body: "No plano você define para onde os arquivos vão." })}
                >
                  <Icon name="move" size={13} /> Mover para…
                </button>
                <button className="btn btn--sm btn--danger" onClick={preparar}>
                  <Icon name="trash" size={13} /> Preparar limpeza
                </button>
              </div>
            </div>
          )}

          {items.length === 0 ? (
            <Card>
              <Empty
                title="Nenhum arquivo com esses filtros"
                hint="Tente outra palavra ou toque em Tudo para ver o que tem nesta pasta."
              />
            </Card>
          ) : mode === "lista" ? (
            <Card flat style={{ overflow: "hidden" }}>
              <FileTable
                items={items}
                score={onlyDisposable}
                columns={["preview", "name", "size", "category", "owner", "lastUse"]}
                colors={Object.fromEntries(assuntos.map((c) => [c.id, c.color]))}
              />
            </Card>
          ) : (
            <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(178px, 1fr))", gap: "var(--sp-3)" }}>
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
                      className="file-tile__thumb"
                      style={{ background: meta.bg }}
                      aria-label={`Ver ${f.name}`}
                    >
                      {f.kind === "imagem" ? (
                        <img
                          src={`/samples/${f.thumb === "photo-1" ? "foto-por-do-sol" : f.thumb === "photo-2" ? "foto-horizonte" : "captura"}.svg`}
                          alt=""
                        />
                      ) : (
                        <Icon
                          name={
                            f.kind === "pdf" || f.kind === "documento"
                              ? "file-text"
                              : f.kind === "video"
                                ? "film"
                                : f.kind === "audio"
                                  ? "music"
                                  : f.kind === "codigo"
                                    ? "code"
                                    : f.kind === "planilha"
                                      ? "grid"
                                      : "file"
                          }
                          size={32}
                          strokeWidth={1.3}
                          style={{ color: meta.fg }}
                        />
                      )}
                      <span className="badge file-tile__badge" style={{ color: meta.fg }}>
                        {meta.label}
                      </span>
                      {f.disposable && (
                        <span className="badge badge--warn file-tile__score">{f.disposableScore}</span>
                      )}
                    </button>
                    <div style={{ padding: "9px 10px", display: "grid", gap: 3, flex: 1 }}>
                      <div className="row-gap" style={{ gap: 6, alignItems: "flex-start" }}>
                        <button
                          className="check"
                          data-checked={isSel}
                          aria-label="Escolher"
                          onClick={() => toggleSelected(f.id)}
                          style={{ width: 14, height: 14, marginTop: 2 }}
                        >
                          {isSel && <Icon name="check" size={9} strokeWidth={3} />}
                        </button>
                        <b className="small" style={{ overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap", minWidth: 0 }} title={f.name}>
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

        <div className="files-foot">
          <span className="row-gap" style={{ gap: 5 }}>
            <Icon name="file" size={11} /> {formatNumber(items.length)} arquivos
          </span>
          <span className="row-gap" style={{ gap: 5 }}>
            <Icon name="database" size={11} /> {formatBytes(totalSize)}
          </span>
          <span className="right row-gap" style={{ gap: 5 }}>
            <Icon name="eye" size={11} /> As miniaturas mostram o conteúdo sem abrir o arquivo
          </span>
        </div>
      </div>
    </div>
  );
}
