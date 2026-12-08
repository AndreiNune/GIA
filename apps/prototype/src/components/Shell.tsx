import type { ReactNode } from "react";
import { Icon, type IconName } from "./Icons";
import { useStore, type RouteId } from "../lib/store";
import { Bar, TrustPill } from "./ui";
import { volumes, files } from "../data/mock";
import { formatBytes } from "../lib/format";

interface NavDef {
  id: RouteId;
  label: string;
  icon: IconName;
  group: "principal" | "seguranca" | "sistema";
  count?: number;
  hint: string;
  danger?: boolean;
}

const NAV: NavDef[] = [
  { id: "painel", label: "Painel", icon: "gauge", group: "principal", hint: "Visão geral do disco" },
  { id: "volumes", label: "Volumes", icon: "drive", group: "principal", count: 4, hint: "Discos, pendrives e nuvem" },
  {
    id: "explorador",
    label: "Explorador",
    icon: "folder-tree",
    group: "principal",
    count: files.length,
    hint: "Árvore, arquivos e prévia",
  },
  { id: "categorias", label: "Categorias", icon: "tags", group: "principal", count: 10, hint: "Agrupamento e regras" },
  {
    id: "descartaveis",
    label: "Descartáveis",
    icon: "trash",
    group: "principal",
    count: 5,
    hint: "Sugestões com motivo",
    danger: true,
  },
  { id: "planos", label: "Planos e histórico", icon: "plan", group: "seguranca", count: 1, hint: "Plano → prévia → confirmação" },
  { id: "permissoes", label: "Permissões", icon: "shield", group: "seguranca", hint: "Admin sob demanda e auditoria" },
  { id: "config", label: "Configurações", icon: "settings", group: "sistema", hint: "Aparência, varredura, agente" },
  { id: "design", label: "Sistema de design", icon: "palette", group: "sistema", hint: "Tokens das duas versões" },
];

const GROUP_LABEL: Record<NavDef["group"], string> = {
  principal: "Organizar",
  seguranca: "Proteger",
  sistema: "Sistema",
};

/** Itens do rail: atalhos primários + tema e usuário no pé. */
const RAIL: RouteId[] = ["painel", "explorador", "categorias", "descartaveis", "planos", "permissoes"];

export function Shell({ children }: { children: ReactNode }) {
  const { route, go, theme, toggleTheme, plans } = useStore();

  const pendingPlans = plans.filter((p) => p.status === "aguardando").length;

  const cVolume = volumes[0];
  const usedPct = 1 - cVolume.free / cVolume.total;

  return (
    <div className="app">
      {/* ------------------------------- rail ------------------------------ */}
      <nav className="rail" aria-label="Atalhos principais">
        <div className="rail__brand" title="DiskMind">
          <Mark size={22} />
        </div>

        {RAIL.map((id) => {
          const item = NAV.find((n) => n.id === id)!;
          const badge = id === "planos" ? pendingPlans : undefined;
          return (
            <button
              key={id}
              className="rail__btn"
              aria-current={route === id ? "page" : undefined}
              data-tip={item.label}
              onClick={() => go(id)}
            >
              <Icon name={item.icon} size={19} />
              {badge ? (
                <span
                  style={{
                    position: "absolute",
                    top: 5,
                    right: 6,
                    minWidth: 14,
                    height: 14,
                    borderRadius: 999,
                    background: "var(--primary)",
                    color: "var(--on-primary)",
                    fontSize: 9,
                    fontWeight: 700,
                    display: "grid",
                    placeItems: "center",
                    padding: "0 3px",
                  }}
                >
                  {badge}
                </span>
              ) : null}
            </button>
          );
        })}

        <div className="rail__spacer" />
        <div className="rail__sep" />
        <button
          className="rail__btn"
          data-tip={theme === "claro" ? "Versão escura" : "Versão clara"}
          onClick={toggleTheme}
          aria-label="Alternar versão clara / escura"
        >
          <Icon name={theme === "claro" ? "moon" : "sun"} size={18} />
        </button>
        <button
          className="rail__btn"
          data-tip="Configurações"
          aria-current={route === "config" ? "page" : undefined}
          onClick={() => go("config")}
        >
          <Icon name="settings" size={18} />
        </button>
        <button className="rail__btn" data-tip="André Nunes · conta local" aria-label="Conta">
          <span
            style={{
              width: 26,
              height: 26,
              borderRadius: "50%",
              background: "var(--brand-gradient)",
              color: "var(--text-on-primary)",
              display: "grid",
              placeItems: "center",
              fontSize: 11,
              fontWeight: 700,
            }}
          >
            AN
          </span>
        </button>
      </nav>

      {/* ----------------------------- sidebar ---------------------------- */}
      <aside className="sidebar" aria-label="Navegação">
        <div className="sidebar__head">
          <div className="sidebar__title">
            DiskMind
            <small>alpha</small>
          </div>
        </div>

        <div className="sidebar__scroll">
          {(["principal", "seguranca", "sistema"] as const).map((group) => (
            <div className="nav-group" key={group}>
              <div className="nav-group__label">{GROUP_LABEL[group]}</div>
              {NAV.filter((n) => n.group === group).map((n) => (
                <button
                  key={n.id}
                  className={`nav-item ${n.danger ? "nav-item--danger" : ""}`}
                  aria-current={route === n.id ? "page" : undefined}
                  onClick={() => go(n.id)}
                  title={n.hint}
                >
                  <span className="nav-item__icon">
                    <Icon name={n.icon} size={16} />
                  </span>
                  <span className="nav-item__text">{n.label}</span>
                  {n.id === "planos" && pendingPlans > 0 ? (
                    <span
                      className="nav-item__count"
                      style={{ background: "var(--primary-soft)", color: "var(--primary)" }}
                    >
                      {pendingPlans}
                    </span>
                  ) : n.count !== undefined ? (
                    <span className="nav-item__count">{n.count}</span>
                  ) : null}
                </button>
              ))}
            </div>
          ))}
        </div>

        <div className="sidebar__foot">
          <div className="mini-disk">
            <div className="mini-disk__row">
              <strong>{cVolume.id} · {cVolume.kind}</strong>
              <span className="mono">{Math.round(usedPct * 100)}%</span>
            </div>
            <Bar value={usedPct} />
            <div className="mini-disk__row">
              <span>{formatBytes(cVolume.total - cVolume.free)} usados</span>
              <span>{formatBytes(cVolume.free)} livres</span>
            </div>
          </div>
          <button className="btn btn--quiet" onClick={() => go("volumes")} style={{ justifyContent: "flex-start" }}>
            <Icon name="scan" size={14} /> Iniciar varredura
          </button>
        </div>
      </aside>

      {/* ------------------------------- main ----------------------------- */}
      <div className="main">
        <Topbar />
        {children}
        <Statusbar />
      </div>
    </div>
  );
}

function Topbar() {
  const { route, go, toast } = useStore();
  const current = NAV.find((n) => n.id === route);

  return (
    <header className="topbar">
      <div className="crumbs">
        <span>DiskMind</span>
        <Icon name="chevron-right" size={12} className="crumbs__sep" />
        <span>{GROUP_LABEL[current?.group ?? "principal"]}</span>
        <Icon name="chevron-right" size={12} className="crumbs__sep" />
        <b>{current?.label ?? "Painel"}</b>
      </div>

      <div className="topbar__spacer" />

      <div className="search" role="search">
        <span className="search__icon">
          <Icon name="search" size={15} />
        </span>
        <input
          type="search"
          placeholder="Buscar arquivos, pastas, categorias…"
          aria-label="Buscar"
          onKeyDown={(e) => {
            if (e.key === "Enter") {
              go("explorador");
              toast({
                tone: "info",
                title: "Busca aplicada no explorador",
                body: "O protótipo filtra por nome, caminho, extensão e marcador.",
              });
            }
          }}
        />
        <kbd>Ctrl K</kbd>
      </div>

      <TrustPill kind="admin" label="Admin nesta sessão · 41 min" />

      <button
        className="btn btn--ghost btn--icon"
        aria-label="Notificações"
        onClick={() =>
          toast({
            tone: "warn",
            title: "1 plano aguardando confirmação",
            body: "“Limpeza de duplicatas e instaladores” · 6,77 GB",
          })
        }
        style={{ position: "relative" }}
      >
        <Icon name="bell" size={17} />
        <span
          style={{
            position: "absolute",
            top: 7,
            right: 8,
            width: 6,
            height: 6,
            borderRadius: 999,
            background: "var(--primary)",
          }}
        />
      </button>
    </header>
  );
}

function Statusbar() {
  const { plans } = useStore();
  const pending = plans.filter((p) => p.status === "aguardando").length;

  return (
    <footer className="statusbar">
      <span className="statusbar__item">
        <span className="led led--busy" /> Varredura incremental C: · 68%
      </span>
      <span className="statusbar__item">
        <Icon name="database" size={11} /> Banco: <strong>diskmind.db</strong> · 41,2 MB
      </span>
      <span className="statusbar__item">
        <Icon name="link" size={11} /> Daemon: <strong>conectado</strong> · pipe nomeado
      </span>
      <span className="statusbar__item">
        <Icon name="shield" size={11} /> Helper: <strong>ativo, só leitura</strong>
      </span>
      <span className="statusbar__spacer" />
      {pending > 0 && (
        <span className="statusbar__item" style={{ color: "var(--primary)" }}>
          <Icon name="plan" size={11} /> {pending} plano aguardando confirmação
        </span>
      )}
      <span className="statusbar__item">
        <Icon name="cpu" size={11} /> 8 threads · prioridade baixa
      </span>
      <span className="statusbar__item">v0.1 alpha · protótipo de interface</span>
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
      <path d="M12 1.6v3.2M12 19.2v3.2M1.6 12h3.2M19.2 12h3.2" stroke="currentColor" strokeWidth="1.5" strokeLinecap="round" />
    </svg>
  );
}
