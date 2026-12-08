import type { ReactNode } from "react";
import { useState } from "react";
import { Icon } from "./Icons";
import { useStore } from "../lib/store";
import { useAppearance } from "../lib/appearance";
import { MODULES, type ModuleId } from "../data/modules";
import { categories, volumes, files } from "../data/mock";
import { formatBytes } from "../lib/format";
import { Bar, Ring } from "./ui";

const GROUPS: { label: string; ids: ModuleId[] }[] = [
  { label: "Conhecer", ids: ["visao", "espacos", "arquivos", "assuntos"] },
  { label: "Cuidar", ids: ["limpeza", "organizar"] },
  { label: "Seu DiskMind", ids: ["aparencia", "permissao", "ajuda", "config"] },
];

const RAIL: ModuleId[] = ["visao", "arquivos", "assuntos", "limpeza", "organizar", "ajuda"];

export function Shell({ children }: { children: ReactNode }) {
  const { route, go, plans, visibleModules, openPreview } = useStore();
  const { mode, toggleMode } = useAppearance();
  const [collapsed, setCollapsed] = useState(false);

  const pending = plans.filter((p) => p.status === "aguardando").length;
  const current = MODULES.find((m) => m.id === route);
  const c = volumes[0];
  const usedPct = 1 - c.free / c.total;
  const recent = files
    .filter((f) => !f.protectedPath)
    .slice(0, 3);

  return (
    <div className={`app ${collapsed ? "app--collapsed" : ""}`}>
      {/* --------------------------------- rail -------------------------------- */}
      <nav className="rail" aria-label="Atalhos">
        <button className="rail__brand" onClick={() => go("visao")} title="DiskMind" aria-label="Ir para a visão geral">
          <Mark size={22} />
        </button>

        {RAIL.filter((id) => visibleModules[id] ?? true).map((id) => {
          const m = MODULES.find((x) => x.id === id)!;
          return (
            <button
              key={id}
              className="rail__btn"
              aria-current={route === id ? "page" : undefined}
              data-tip={m.label}
              onClick={() => go(id)}
            >
              <Icon name={m.icon} size={19} />
              {id === "organizar" && pending > 0 && (
                <span className="rail__dot" aria-label={`${pending} plano aguardando`} />
              )}
            </button>
          );
        })}

        <div className="rail__spacer" />
        <div className="rail__sep" />
        <button
          className="rail__btn"
          data-tip={mode === "claro" ? "Usar modo escuro" : "Usar modo claro"}
          onClick={toggleMode}
          aria-label="Trocar entre modo claro e escuro"
        >
          <Icon name={mode === "claro" ? "moon" : "sun"} size={18} />
        </button>
        <button
          className="rail__btn"
          data-tip="Aparência"
          aria-current={route === "aparencia" ? "page" : undefined}
          onClick={() => go("aparencia")}
        >
          <Icon name="palette" size={18} />
        </button>
        <button className="rail__btn" data-tip="Sua conta" aria-label="Conta">
          <span className="rail__avatar">AN</span>
        </button>
      </nav>

      {/* -------------------------------- sidebar ------------------------------ */}
      <aside className="sidebar" aria-label="Menu">
        <div className="sidebar__head">
          <button
            className="btn btn--ghost btn--icon btn--sm"
            onClick={() => setCollapsed((v) => !v)}
            aria-label={collapsed ? "Mostrar menu" : "Esconder menu"}
            title={collapsed ? "Mostrar menu" : "Esconder menu"}
          >
            <Icon name={collapsed ? "chevron-right" : "chevron-left"} size={15} />
          </button>
          <div className="sidebar__title">
            DiskMind
            <small>alpha</small>
          </div>
        </div>

        <div className="sidebar__scroll">
          {GROUPS.map((group) => {
            const items = group.ids.filter((id) => visibleModules[id] ?? true);
            if (items.length === 0) return null;
            return (
              <div className="nav-group" key={group.label}>
                <div className="nav-group__label">{group.label}</div>
                {items.map((id) => {
                  const m = MODULES.find((x) => x.id === id)!;
                  return (
                    <button
                      key={id}
                      className="nav-item"
                      aria-current={route === id ? "page" : undefined}
                      onClick={() => go(id)}
                      title={m.summary}
                    >
                      <span className="nav-item__icon">
                        <Icon name={m.icon} size={16} />
                      </span>
                      <span className="nav-item__text">{m.label}</span>
                      {id === "assuntos" && <span className="nav-item__count">{categories.length}</span>}
                      {id === "organizar" && pending > 0 && (
                        <span className="nav-item__count nav-item__count--accent">{pending}</span>
                      )}
                      {id === "limpeza" && <span className="nav-item__count">2.903</span>}
                    </button>
                  );
                })}
              </div>
            );
          })}

          <div className="nav-group">
            <div className="nav-group__label">
              Vistos há pouco
              <button
                className="btn btn--ghost btn--icon btn--sm"
                onClick={() => go("arquivos")}
                aria-label="Ver todos os arquivos"
                title="Ver todos os arquivos"
              >
                <Icon name="chevron-right" size={12} />
              </button>
            </div>
            {recent.map((f) => (
              <button key={f.id} className="nav-item nav-item--file" onClick={() => openPreview(f)}>
                <span className="nav-item__icon">
                  <Icon
                    name={
                      f.kind === "imagem"
                        ? "image"
                        : f.kind === "pdf" || f.kind === "documento"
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
                    size={15}
                  />
                </span>
                <span className="nav-item__text">{f.name}</span>
              </button>
            ))}
          </div>
        </div>

        <div className="sidebar__foot">
          <div className="mini-disk">
            <div className="mini-disk__row">
              <strong>{c.id}</strong>
              <span className="mono">{Math.round(usedPct * 100)}% usado</span>
            </div>
            <Bar value={usedPct} />
            <div className="mini-disk__row">
              <span>{formatBytes(c.free, 1)} livres</span>
              <button
                className="btn btn--sm btn--ghost"
                onClick={() => go("espacos")}
                style={{ height: 20, padding: "0 4px" }}
              >
                Ver espaços
              </button>
            </div>
          </div>
        </div>
      </aside>

      {/* --------------------------------- main -------------------------------- */}
      <div className="main">
        <Topbar currentLabel={current?.label ?? ""} />
        {children}
        <Statusbar />
      </div>
    </div>
  );
}

function Topbar({ currentLabel }: { currentLabel: string }) {
  const { toast, go, visibleModules } = useStore();
  const [query, setQuery] = useState("");

  return (
    <header className="topbar">
      <div className="crumbs">
        <span>DiskMind</span>
        <Icon name="chevron-right" size={12} className="crumbs__sep" />
        <b>{currentLabel}</b>
      </div>

      <div className="topbar__spacer" />

      <div className="search" role="search">
        <span className="search__icon">
          <Icon name="search" size={15} />
        </span>
        <input
          type="search"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          placeholder="Procure um arquivo, pasta ou assunto"
          aria-label="Procurar"
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              if (visibleModules.arquivos) {
                go("arquivos");
                toast({
                  title: "Mostrando resultados em Arquivos",
                  body: `Procurando por “${query}”. Filtre pelo nome ou pelo assunto.`,
                  tone: "info",
                });
              } else {
                go("ajuda");
                toast({
                  title: "A busca fica em Arquivos",
                  body: "Esse módulo está oculto. Você pode mostrá-lo em Configurações → Navegação.",
                  tone: "warn",
                });
              }
            }
          }}
        />
        <kbd>Ctrl K</kbd>
      </div>

      <button
        className="trust-pill trust-pill--admin"
        onClick={() => go("permissao")}
        title="Ver o que está autorizado"
      >
        <span className="trust-pill__dot" />
        Acesso extra liberado
      </button>

      <button
        className="btn btn--ghost btn--icon"
        aria-label="Avisos"
        onClick={() =>
          toast({
            tone: "warn",
            title: "1 organização esperando você",
            body: "“Limpeza de cópias e sobras” · 6,77 GB · veja antes de confirmar",
          })
        }
        style={{ position: "relative" }}
      >
        <Icon name="bell" size={17} />
        <span className="topbar__notif" />
      </button>
    </header>
  );
}

function Statusbar() {
  const { plans, go } = useStore();
  const pending = plans.filter((p) => p.status === "aguardando").length;

  return (
    <footer className="statusbar">
      <span className="statusbar__item">
        <span className="led led--busy" /> Procurando arquivos em C: · 68%
      </span>
      <span className="statusbar__item">Última atualização: há 4 min</span>
      <span className="statusbar__item">
        <Icon name="drive" size={11} /> 3 espaços · 617.402 arquivos
      </span>
      <span className="statusbar__spacer" />
      {pending > 0 && (
        <button className="statusbar__link" onClick={() => go("organizar")}>
          <Icon name="plan" size={11} /> {pending} organização esperando você
        </button>
      )}
      <button className="statusbar__link" onClick={() => go("ajuda")}>
        <Icon name="help" size={11} /> Precisa de ajuda?
      </button>
    </footer>
  );
}

/** Marca: um disco com uma “mente” — núcleo e órbitas. */
export function Mark({ size = 22 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <circle cx="12" cy="12" r="8.2" stroke="currentColor" strokeWidth="1.5" opacity="0.55" />
      <circle cx="12" cy="12" r="4.2" stroke="currentColor" strokeWidth="1.7" />
      <circle cx="12" cy="12" r="1.5" fill="currentColor" />
      <path
        d="M12 1.6v3.2M12 19.2v3.2M1.6 12h3.2M19.2 12h3.2"
        stroke="currentColor"
        strokeWidth="1.5"
        strokeLinecap="round"
      />
    </svg>
  );
}

export { Ring };
