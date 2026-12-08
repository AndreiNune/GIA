import { useState } from "react";
import { Card, CardHead, Switch, Alert, Bar } from "../components/ui";
import { Icon } from "../components/Icons";
import { useStore } from "../lib/store";

const SECTIONS = [
  "Aparência",
  "Varredura",
  "Prévia de arquivos",
  "Planos e exclusão",
  "Agente de IA",
  "Dados e privacidade",
] as const;

export function Configuracoes() {
  const { theme, setTheme, toast } = useStore();
  const [section, setSection] = useState<(typeof SECTIONS)[number]>("Aparência");
  const [opts, setOpts] = useState({
    autoTheme: false,
    motion: true,
    thumbs: true,
    thumbPdf: true,
    thumbVideo: true,
    thumbOnScan: false,
    keepThumbDays: true,
    secondConfirm: true,
    permanentDelete: false,
    undoWindow: true,
    agentRead: true,
    agentPlan: true,
    agentGrant: false,
    telemetry: false,
    lowPriority: true,
    restorePoint: true,
  });

  const set = (k: keyof typeof opts) => (v: boolean) => setOpts((o) => ({ ...o, [k]: v }));

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Configurações</p>
          <h1 className="page-title">Preferências do DiskMind</h1>
          <p className="page-sub">
            Interface em português do Brasil. As escolhas aqui não alteram nenhuma regra de proteção:
            confirmação de plano e pastas protegidas são fixas.
          </p>
        </div>
      </div>

      <div className="settings-grid">
        <nav className="settings-nav" aria-label="Seções de configuração">
          {SECTIONS.map((s) => (
            <button key={s} aria-current={section === s} onClick={() => setSection(s)}>
              {s}
            </button>
          ))}
        </nav>

        <div className="stack" style={{ gap: "var(--sp-4)" }}>
          {section === "Aparência" && (
            <>
              <Card>
                <CardHead title="Versão da interface" sub="Duas versões completas, com os mesmos componentes" icon="palette" />
                <div className="card__body">
                  <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(220px, 1fr))" }}>
                    <ThemeCard
                      active={theme === "claro"}
                      onClick={() => setTheme("claro")}
                      title="Clara"
                      desc="Branco + azul-céu, com transições de tonalidade"
                      preview="claro"
                    />
                    <ThemeCard
                      active={theme === "escuro"}
                      onClick={() => setTheme("escuro")}
                      title="Escura"
                      desc="Preto + amarelo/dourado, contraste alto"
                      preview="escuro"
                    />
                  </div>
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Seguir o tema do Windows</b>
                    <small>Alterna automaticamente com a configuração do sistema</small>
                  </div>
                  <Switch checked={opts.autoTheme} onChange={set("autoTheme")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Animações e transições</b>
                    <small>Desative para reduzir movimento e uso de CPU</small>
                  </div>
                  <Switch checked={opts.motion} onChange={set("motion")} />
                </div>
              </Card>

              <Alert tone="info" icon="info">
                <b>Não há versão “cinza” mas existe um caminho.</b>
                <p>
                  As duas versões usam exatamente os mesmos tokens semânticos. Trocar uma cor é mexer
                  em um arquivo só — o mesmo vale para o tema do egui.
                </p>
              </Alert>
            </>
          )}

          {section === "Varredura" && (
            <Card>
              <CardHead title="Como a varredura se comporta" icon="scan" />
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Prioridade baixa de CPU e disco</b>
                  <small>O computador continua responsivo durante a varredura</small>
                </div>
                <Switch checked={opts.lowPriority} onChange={set("lowPriority")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>1 thread em HD e disco externo</b>
                  <small>Discos lentos não se beneficiam de paralelismo</small>
                </div>
                <Switch checked onChange={() => {}} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Varredura incremental</b>
                  <small>Reenumera e só regrava o que mudou (tamanho, data, ID)</small>
                </div>
                <Switch checked onChange={() => {}} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Threads para SSD interno</b>
                  <small>Ajuste fino; 8 é o padrão em máquinas modestas</small>
                </div>
                <div className="row-gap" style={{ gap: 10 }}>
                  <Bar value={0.67} />
                  <span className="small mono">8</span>
                </div>
              </div>
            </Card>
          )}

          {section === "Prévia de arquivos" && (
            <>
              <Card>
                <CardHead
                  title="Miniaturas e prévias"
                  sub="Ver o conteúdo antes de decidir para onde o arquivo vai"
                  icon="eye"
                />
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Mostrar miniaturas em listas e grades</b>
                    <small>Imagens, capturas e miniaturas de vídeo</small>
                  </div>
                  <Switch checked={opts.thumbs} onChange={set("thumbs")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Prévia da primeira página de PDFs</b>
                    <small>Renderizada localmente, sem enviar o arquivo para lugar nenhum</small>
                  </div>
                  <Switch checked={opts.thumbPdf} onChange={set("thumbPdf")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Miniatura de quadro de vídeos</b>
                    <small>Extraída sem reproduzir o arquivo inteiro</small>
                  </div>
                  <Switch checked={opts.thumbVideo} onChange={set("thumbVideo")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Gerar miniaturas durante a varredura</b>
                    <small>
                      Desligado por padrão: gera na primeira vez que você abre a prévia, para não
                      atrasar a varredura
                    </small>
                  </div>
                  <Switch checked={opts.thumbOnScan} onChange={set("thumbOnScan")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Guardar miniaturas em cache</b>
                    <small>Em disco, dentro da pasta do DiskMind; apagar o cache é seguro</small>
                  </div>
                  <Switch checked={opts.keepThumbDays} onChange={set("keepThumbDays")} />
                </div>
              </Card>
              <Alert tone="warn" icon="shield">
                <b>Prévia é somente leitura.</b>
                <p>
                  Abrir a prévia não altera o arquivo, não atualiza o último acesso de forma intencional
                  e não envia conteúdo para a rede. A prévia existe para a decisão; a decisão continua
                  exigindo plano e confirmação.
                </p>
              </Alert>
            </>
          )}

          {section === "Planos e exclusão" && (
            <Card>
              <CardHead title="Proteções" sub="Estas opções não podem ser desligadas por completo" icon="shield-alert" />
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Segunda confirmação em planos grandes</b>
                  <small>Acima de 5 GB ou muitos itens</small>
                </div>
                <Switch checked={opts.secondConfirm} onChange={set("secondConfirm")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Oferecer exclusão permanente</b>
                  <small>Exige confirmação separada; nunca é oferecida ao agente</small>
                </div>
                <Switch checked={opts.permanentDelete} onChange={set("permanentDelete")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Janela para desfazer movimentos</b>
                  <small>Histórico permite reverter enquanto os arquivos existirem</small>
                </div>
                <Switch checked={opts.undoWindow} onChange={set("undoWindow")} />
              </div>
              <div className="setting-row">
                <div className="setting-row__text">
                  <b>Ponto de restauração antes de plano grande</b>
                  <small>Opcional; aumenta a segurança com custo de tempo</small>
                </div>
                <Switch checked={opts.restorePoint} onChange={set("restorePoint")} />
              </div>
            </Card>
          )}

          {section === "Agente de IA" && (
            <>
              <Card>
                <CardHead title="O que o agente pode fazer" sub="O agente propõe e explica; quem autoriza é o humano" icon="sparkles" />
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Consultar o inventário</b>
                    <small>Somente leitura pelo canal MCP</small>
                  </div>
                  <Switch checked={opts.agentRead} onChange={set("agentRead")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Propor planos</b>
                    <small>Planos do agente sempre aparecem como proposta e nunca se confirmam sozinhos</small>
                  </div>
                  <Switch checked={opts.agentPlan} onChange={set("agentPlan")} />
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Conceder admin</b>
                    <small style={{ color: "var(--danger)" }}>
                      Sempre bloqueado: o agente não tem acesso a privilege_grant
                    </small>
                  </div>
                  <Switch checked={opts.agentGrant} onChange={() => toast({ tone: "danger", title: "Ação bloqueada", body: "O agente nunca pode conceder admin. Esta opção é fixa." })} />
                </div>
              </Card>
              <Alert tone="info" icon="terminal">
                <b>Canal MCP separado.</b>
                <p>
                  GUI, CLI e agente são clientes do daemon pelas mesmas operações. O agente usa um canal
                  próprio, sem permissão para conceder admin nem confirmar planos destrutivos.
                </p>
              </Alert>
            </>
          )}

          {section === "Dados e privacidade" && (
            <>
              <Card>
                <CardHead title="Onde ficam os dados" icon="database" />
                <div className="card__body">
                  <dl className="meta-list">
                    <div><dt>Banco</dt><dd className="mono">%LOCALAPPDATA%\DiskMind\diskmind.db</dd></div>
                    <div><dt>Tamanho</dt><dd>41,2 MB · SQLite</dd></div>
                    <div><dt>Caminhos</dt><dd>guardados como árvore (pasta pai + nome)</dd></div>
                    <div><dt>Rede</dt><dd>nenhuma — comunicação só por pipe local</dd></div>
                  </dl>
                </div>
                <div className="setting-row">
                  <div className="setting-row__text">
                    <b>Enviar telemetria anônima</b>
                    <small>Desligado por padrão. O DiskMind não envia nomes de arquivos.</small>
                  </div>
                  <Switch checked={opts.telemetry} onChange={set("telemetry")} />
                </div>
              </Card>
              <div className="row-gap">
                <button className="btn btn--quiet" onClick={() => toast({ tone: "ok", title: "Miniaturas limpas", body: "O cache é reconstruído sob demanda." })}>
                  <Icon name="trash" size={14} /> Limpar cache de miniaturas
                </button>
                <button className="btn btn--ghost" onClick={() => toast({ tone: "info", title: "Exportar inventário", body: "CSV com caminhos e tamanhos, sem conteúdo dos arquivos." })}>
                  <Icon name="download" size={14} /> Exportar inventário
                </button>
              </div>
            </>
          )}
        </div>
      </div>
    </div>
  );
}

function ThemeCard({
  active,
  onClick,
  title,
  desc,
  preview,
}: {
  active: boolean;
  onClick: () => void;
  title: string;
  desc: string;
  preview: "claro" | "escuro";
}) {
  return (
    <button
      onClick={onClick}
      aria-pressed={active}
      style={{
        textAlign: "left",
        borderRadius: "var(--r-md)",
        border: `1px solid ${active ? "var(--primary)" : "var(--border)"}`,
        boxShadow: active ? "var(--focus-ring)" : "var(--shadow-xs)",
        overflow: "hidden",
        padding: 0,
        background: "var(--surface)",
      }}
    >
      <div
        style={{
          height: 88,
          display: "grid",
          gridTemplateColumns: "26px 1fr",
          background: preview === "claro" ? "#eef5fc" : "#08080a",
          borderBottom: "1px solid var(--border)",
        }}
      >
        <div
          style={{
            background: preview === "claro" ? "linear-gradient(180deg,#f7fbff,#e9f3fc)" : "linear-gradient(180deg,#0d0d10,#08080a)",
            borderRight: preview === "claro" ? "1px solid #d8e7f5" : "1px solid #26262d",
            display: "grid",
            gap: 4,
            placeContent: "start center",
            paddingTop: 8,
          }}
        >
          {[0, 1, 2].map((i) => (
            <span
              key={i}
              style={{
                width: 10,
                height: 3,
                borderRadius: 2,
                background: preview === "claro" ? "#c3d6e8" : "#33333c",
              }}
            />
          ))}
        </div>
        <div style={{ padding: 8, display: "grid", gap: 5, alignContent: "start" }}>
          <span
            style={{
              height: 6,
              width: "46%",
              borderRadius: 3,
              background: preview === "claro" ? "#1a88db" : "#e0b13a",
            }}
          />
          <span style={{ height: 16, borderRadius: 4, background: preview === "claro" ? "#ffffff" : "#16161a", border: `1px solid ${preview === "claro" ? "#d8e7f5" : "#26262d"}` }} />
          <span style={{ height: 16, borderRadius: 4, background: preview === "claro" ? "#ffffff" : "#16161a", border: `1px solid ${preview === "claro" ? "#d8e7f5" : "#26262d"}` }} />
          <span
            style={{
              height: 5,
              width: "70%",
              borderRadius: 3,
              background: preview === "claro" ? "#b9e0fe" : "#3b3118",
            }}
          />
        </div>
      </div>
      <div style={{ padding: "10px 12px", display: "grid", gap: 2 }}>
        <div className="row-gap" style={{ justifyContent: "space-between" }}>
          <b className="small">{title}</b>
          {active && <Icon name="check-circle" size={14} style={{ color: "var(--primary)" }} />}
        </div>
        <span className="tiny muted">{desc}</span>
      </div>
    </button>
  );
}
