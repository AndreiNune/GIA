import { Card, CardHead, Alert, Bar, Ring, Stat, TrustPill, Stepper, Switch } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { useStore } from "../lib/store";
import { useState } from "react";

const BRAND_CLARO = [
  ["50", "#f0f8ff"],
  ["100", "#dcefff"],
  ["200", "#b9e0fe"],
  ["300", "#86cbfb"],
  ["400", "#4aaef4"],
  ["500", "#1e90e3"],
  ["600", "#0d72be"],
  ["700", "#0a5795"],
  ["800", "#0b4173"],
  ["900", "#0d2f52"],
];

const BRAND_ESCURO = [
  ["50", "#1e1a10"],
  ["100", "#2a2313"],
  ["200", "#3b3118"],
  ["300", "#5d4a1c"],
  ["400", "#8f7021"],
  ["500", "#c2992c"],
  ["600", "#dfb43c"],
  ["700", "#efc554"],
  ["800", "#f7d97e"],
  ["900", "#fdefc2"],
];

const ICON_GRID: IconName[] = [
  "gauge", "drive", "folder-tree", "tags", "trash", "plan", "shield", "settings",
  "search", "sun", "moon", "chevron-right", "check", "x", "alert", "info",
  "file-text", "image", "film", "music", "archive", "code", "file", "grid",
  "list", "scan", "play", "pause", "more", "eye", "lock", "sparkles",
  "clock", "hash", "database", "copy", "filter", "external", "bell", "user",
  "cpu", "pie", "layers", "folder", "refresh", "undo", "history", "download",
  "key", "ban", "palette", "link", "cloud", "monitor", "terminal", "sliders",
];

export function DesignSistema() {
  const { theme, setTheme } = useStore();
  const [demoSwitch, setDemoSwitch] = useState(true);
  const palette = theme === "claro" ? BRAND_CLARO : BRAND_ESCURO;

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Sistema de design</p>
          <h1 className="page-title">Tokens das duas versões</h1>
          <p className="page-sub">
            Fonte única de verdade: os mesmos nomes de token valem para o protótipo web e para o tema
            do egui (crates/dm-theme). Claro = branco + azul-céu com transições de tonalidade. Escuro =
            preto + dourado, com o dourado reservado a marca, ação e foco.
          </p>
        </div>
        <div className="page-head__actions">
          <div className="theme-toggle" role="group" aria-label="Versão">
            <button aria-pressed={theme === "claro"} onClick={() => setTheme("claro")} aria-label="Versão clara">
              <Icon name="sun" size={14} />
            </button>
            <button aria-pressed={theme === "escuro"} onClick={() => setTheme("escuro")} aria-label="Versão escura">
              <Icon name="moon" size={14} />
            </button>
          </div>
        </div>
      </div>

      <div className="grid grid--2">
        <Card>
          <CardHead title={`Escala de marca — versão ${theme}`} sub="Transições de tonalidade, do mais claro ao profundo" icon="palette" />
          <div className="card__body">
            <div className="palette">
              {palette.map(([name, hex]) => (
                <div key={name} className="palette__sw">
                  <div className="palette__chip" style={{ background: hex }} />
                  <div className="palette__name">{name}</div>
                </div>
              ))}
            </div>
            <div className="divider" />
            <div className="palette">
              {[
                ["primary", "var(--primary)"],
                ["primary-soft", "var(--primary-soft)"],
                ["ok", "var(--ok)"],
                ["warn", "var(--warn)"],
                ["danger", "var(--danger)"],
                ["info", "var(--info)"],
              ].map(([name, color]) => (
                <div key={name} className="palette__sw">
                  <div className="palette__chip" style={{ background: color }} />
                  <div className="palette__name">{name}</div>
                </div>
              ))}
            </div>
          </div>
        </Card>

        <Card>
          <CardHead title="Superfícies e tinta" sub="Uma cor de fundo, três superfícies, quatro níveis de texto" icon="layers" />
          <div className="card__body" style={{ display: "grid", gap: 8 }}>
            {[
              ["--bg", "fundo da aplicação"],
              ["--surface", "cards e barras"],
              ["--surface-2", "campos e cabeçalhos"],
              ["--surface-3", "áreas internas"],
              ["--text", "texto principal"],
              ["--text-muted", "texto secundário"],
              ["--faint", "texto discreto"],
              ["--border", "linhas e contornos"],
            ].map(([token, use]) => (
              <div key={token} className="row-gap" style={{ gap: 10 }}>
                <span
                  style={{
                    width: 34,
                    height: 22,
                    borderRadius: 5,
                    border: "1px solid var(--border)",
                    background:
                      token === "--faint" ? "var(--text-faint)" : `var(${token})`,
                  }}
                />
                <code className="small mono" style={{ color: "var(--text)" }}>{token}</code>
                <span className="tiny faint right">{use}</span>
              </div>
            ))}
          </div>
        </Card>
      </div>

      <Card>
        <CardHead title="Botões" sub="Primário, secundário, fantasma, perigo — mesmos estados nas duas versões" icon="square-stack" />
        <div className="card__body">
          <div className="row-gap" style={{ gap: 10 }}>
            <button className="btn btn--primary"><Icon name="scan" size={14} /> Ação primária</button>
            <button className="btn"><Icon name="folder" size={14} /> Secundário</button>
            <button className="btn btn--quiet">Quieto</button>
            <button className="btn btn--ghost">Fantasma</button>
            <button className="btn btn--danger"><Icon name="trash" size={14} /> Destrutivo</button>
            <button className="btn btn--primary" disabled>Desabilitado</button>
            <button className="btn btn--toggled"><Icon name="check" size={14} /> Selecionado</button>
            <div className="btn-group">
              <button className="btn" aria-pressed="true">Lista</button>
              <button className="btn" aria-pressed="false">Grade</button>
            </div>
          </div>
          <div className="divider" />
          <div className="row-gap" style={{ gap: 8 }}>
            <span className="badge">neutro</span>
            <span className="badge badge--primary">marca</span>
            <span className="badge badge--ok">verificado</span>
            <span className="badge badge--warn">estimado</span>
            <span className="badge badge--danger">protegido</span>
            <span className="badge badge--dashed">rascunho</span>
            <span className="chip">chip</span>
            <span className="chip" aria-pressed="true">chip ativo</span>
            <TrustPill kind="verificado" />
            <TrustPill kind="estimado" />
            <TrustPill kind="admin" label="Admin · 41 min" />
            <Switch checked={demoSwitch} onChange={setDemoSwitch} label="switch" />
          </div>
        </div>
      </Card>

      <div className="grid grid--3">
        <Card>
          <CardHead title="Indicadores" icon="pie" />
          <div className="card__body" style={{ display: "grid", gap: 14, justifyItems: "center" }}>
            <Ring value={0.77} label="em uso" display="77%" />
            <div style={{ width: "100%", display: "grid", gap: 6 }}>
              <Bar value={0.77} size="lg" />
              <Bar value={0.42} tone="ok" />
              <Bar value={0.31} tone="warn" />
            </div>
          </div>
        </Card>
        <Card>
          <CardHead title="Estatística" icon="gauge" />
          <div className="card__body" style={{ padding: 0 }}>
            <Stat label="Provável descarte" value="1,10" unit="GB" foot={<span>2.903 itens sugeridos</span>} icon="trash" tone="warn" />
          </div>
        </Card>
        <Card>
          <CardHead title="Fluxo de plano" icon="plan" />
          <div className="card__body" style={{ display: "grid", gap: 14 }}>
            <Stepper steps={["Plano", "Prévia", "Token", "Executar"]} current={2} />
            <Stepper steps={["Plano", "Prévia", "Token", "Executar"]} current={-1} />
          </div>
        </Card>
      </div>

      <Card>
        <CardHead title="Ícones" sub="Traço 1,75 · grade 24 × 24 · currentColor" icon="star" />
        <div className="card__body">
          <div style={{ display: "grid", gridTemplateColumns: "repeat(auto-fill, minmax(58px, 1fr))", gap: 6 }}>
            {ICON_GRID.map((name) => (
              <div
                key={name}
                style={{
                  display: "grid",
                  gap: 4,
                  placeItems: "center",
                  padding: "9px 4px",
                  borderRadius: 8,
                  border: "1px solid var(--divider)",
                  background: "var(--surface-2)",
                }}
                title={name}
              >
                <Icon name={name} size={18} />
                <span className="tiny faint" style={{ fontSize: 8.5, textAlign: "center", lineHeight: 1.1 }}>
                  {name}
                </span>
              </div>
            ))}
          </div>
        </div>
      </Card>

      <div className="grid grid--2">
        <Card>
          <CardHead title="Tipografia" sub="Inter / Segoe UI Variable · números tabulares" icon="file-text" />
          <div className="card__body" style={{ display: "grid", gap: 10 }}>
            {[
              ["page-title", "34 / 680 · títulos de página"],
              ["2xl", "26 / 660 · títulos de seção"],
              ["lg", "15 / 650 · título de card"],
              ["md", "13,5 / 400 · corpo"],
              ["sm", "12,5 / 550 · tabelas e rótulos"],
              ["xs", "11,5 / 600 · metadados"],
              ["2xs", "10,5 / 700 · rótulos em caixa alta"],
            ].map(([size, desc]) => (
              <div key={size} className="row-gap" style={{ justifyContent: "space-between" }}>
                <span
                  style={{
                    fontSize:
                      size === "page-title" ? 26 : size === "2xl" ? 20 : size === "lg" ? 15 : size === "md" ? 13.5 : size === "sm" ? 12.5 : size === "xs" ? 11.5 : 10.5,
                    fontWeight: size === "2xl" ? 660 : 550,
                  }}
                >
                  DiskMind organiza o disco
                </span>
                <span className="tiny faint mono nowrap">{desc}</span>
              </div>
            ))}
            <div className="divider" />
            <div className="mono small">C:\Users\andre\Documentos\contrato.pdf · 2,71 MB</div>
          </div>
        </Card>

        <Card>
          <CardHead title="Regras das duas versões" icon="sliders" />
          <div className="card__body" style={{ display: "grid", gap: 10 }}>
            {[
              ["Mesmos tokens", "Nenhum componente conhece a cor literal; tudo vem de token semântico."],
              ["Dourado é acento", "Na versão escura o dourado nunca vira fundo grande — só marca, ação e foco."],
              ["Azul é o eixo", "Na versão clara o azul vai do pálido (fundos) ao profundo (texto e ação)."],
              ["Selo de confiança", "Verde = verificado, âmbar = estimado, dourado = admin da sessão."],
              ["Contraste", "Texto principal acima de 7:1; metadados acima de 4,5:1."],
              ["Foco visível", "Anel de 3px em toda interação de teclado, nas duas versões."],
            ].map(([t, d]) => (
              <div key={t} className="row-gap" style={{ gap: 9, alignItems: "flex-start" }}>
                <Icon name="check" size={12} style={{ color: "var(--primary)", flex: "none", marginTop: 4 }} />
                <div>
                  <div className="small" style={{ fontWeight: 600 }}>{t}</div>
                  <div className="tiny muted">{d}</div>
                </div>
              </div>
            ))}
          </div>
        </Card>
      </div>

      <Alert tone="info" icon="info">
        <b>Este protótipo é a especificação viva.</b>
        <p>
          Cada componente daqui tem um equivalente planejado em egui. A tradução dos tokens está em
          <span className="mono"> crates/dm-theme</span>; o mapeamento componente a componente fica em
          <span className="mono"> docs/design-system.md</span>.
        </p>
      </Alert>
    </div>
  );
}
