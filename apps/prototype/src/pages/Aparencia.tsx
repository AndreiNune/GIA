import { useState } from "react";
import { Card, CardHead, Alert, Switch } from "../components/ui";
import { Icon, type IconName } from "../components/Icons";
import { useStore } from "../lib/store";
import {
  ACCENT_SUGGESTIONS,
  CATEGORY_PALETTE,
  CATEGORY_ICONS,
  DEFAULT_CATEGORY_COLORS,
  describeContrast,
  useAppearance,
} from "../lib/appearance";
import { CATEGORIAS, categoriasComCor } from "../lib/categorias";
import { ICON_LABELS } from "../data/modules";
import { normalizeHex } from "../theme/color";
import { ConfirmDialog } from "../components/ConfirmDialog";

export function Aparencia() {
  const { toast, go } = useStore();
  const {
    mode,
    followSystem,
    look,
    setLook,
    setMode,
    setFollowSystem,
    categoryColors,
    setCategoryColor,
    setCategoryIcon,
    resetCategory,
    resetAll,
  } = useAppearance();

  const [tab, setTab] = useState<"cores" | "assuntos">("cores");
  const [hexDraft, setHexDraft] = useState(look.accent);
  const [confirmReset, setConfirmReset] = useState(false);
  const [iconFor, setIconFor] = useState<string | null>(null);

  const aplicado = normalizeHex(look.accent);
  const contraste = describeContrast(aplicado, "var(--surface)");

  const setAccent = (color: string) => {
    const hex = normalizeHex(color);
    setHexDraft(hex);
    setLook({ accent: hex });
  };

  return (
    <div className="view">
      <div className="page-head">
        <div className="page-head__text">
          <p className="eyebrow">Aparência</p>
          <h1 className="page-title">Deixe o DiskMind com a sua cara</h1>
          <p className="page-sub">
            Escolha a cor principal, o tom do fundo, os cantos e o tamanho do texto. As mudanças valem
            só para você e aparecem na hora — nenhum arquivo é tocado.
          </p>
        </div>
        <div className="page-head__actions">
          <button className="btn btn--quiet" onClick={() => setConfirmReset(true)}>
            <Icon name="undo" size={14} /> Voltar ao padrão
          </button>
          <button
            className="btn btn--primary"
            onClick={() =>
              toast({
                tone: "ok",
                title: "Aparência guardada",
                body: "Suas escolhas ficam salvas neste computador e voltam na próxima vez.",
              })
            }
          >
            <Icon name="check" size={14} /> Pronto
          </button>
        </div>
      </div>

      <div className="btn-group" style={{ alignSelf: "flex-start" }}>
        <button className="btn" aria-pressed={tab === "cores"} onClick={() => setTab("cores")}>
          <Icon name="palette" size={14} /> Cores da aplicação
        </button>
        <button className="btn" aria-pressed={tab === "assuntos"} onClick={() => setTab("assuntos")}>
          <Icon name="tags" size={14} /> Cores dos assuntos
        </button>
      </div>

      {tab === "cores" ? (
        <div className="look-grid">
          <div className="stack" style={{ gap: "var(--sp-4)" }}>
            <Card>
              <CardHead
                title="Modo claro e escuro"
                sub="Cada modo guarda a sua própria cor principal"
                icon="sun-moon"
              />
              <div className="card__body" style={{ display: "grid", gap: "var(--sp-3)" }}>
                <div className="grid" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(190px, 1fr))" }}>
                  <ModeCard
                    active={mode === "claro"}
                    disabled={followSystem}
                    onClick={() => setMode("claro")}
                    title="Claro"
                    desc="Fundo branco, texto escuro"
                    variant="claro"
                  />
                  <ModeCard
                    active={mode === "escuro"}
                    disabled={followSystem}
                    onClick={() => setMode("escuro")}
                    title="Escuro"
                    desc="Fundo preto, texto claro"
                    variant="escuro"
                  />
                </div>
                <div className="row-gap" style={{ justifyContent: "space-between", gap: 12 }}>
                  <div style={{ minWidth: 0 }}>
                    <div className="small" style={{ fontWeight: 600 }}>Seguir o computador</div>
                    <div className="tiny muted">
                      Troca de modo junto com o Windows. Suas cores são mantidas.
                    </div>
                  </div>
                  <Switch checked={followSystem} onChange={setFollowSystem} />
                </div>
              </div>
            </Card>

            <Card>
              <CardHead
                title="Cor principal"
                sub="É a cor dos botões, do item selecionado, dos destaques e das linhas do gráfico"
                icon="paint"
              />
              <div className="card__body" style={{ display: "grid", gap: "var(--sp-4)" }}>
                <div className="swatches">
                  {ACCENT_SUGGESTIONS.map((s) => {
                    const on = aplicado.toLowerCase() === s.color.toLowerCase();
                    return (
                      <button
                        key={s.color}
                        className="swatch-btn"
                        aria-pressed={on}
                        onClick={() => setAccent(s.color)}
                        title={s.name}
                      >
                        <span className="swatch-btn__chip" style={{ background: s.color }}>
                          {on && <Icon name="check" size={14} strokeWidth={3} />}
                        </span>
                        <span className="swatch-btn__name">{s.name}</span>
                      </button>
                    );
                  })}
                </div>

                <div className="row-gap" style={{ gap: 12, flexWrap: "wrap" }}>
                  <div className="color-field">
                    <input
                      type="color"
                      value={aplicado}
                      onChange={(e) => setAccent(e.target.value)}
                      aria-label="Escolher uma cor"
                    />
                    <input
                      type="text"
                      value={hexDraft.toUpperCase()}
                      spellCheck={false}
                      aria-label="Código da cor"
                      onChange={(e) => {
                        const v = e.target.value;
                        setHexDraft(v);
                        if (/^#?[0-9a-fA-F]{6}$/.test(v)) setAccent(v);
                      }}
                    />
                  </div>
                  <span className="small muted">
                    Escolha qualquer cor: o DiskMind ajusta o tom para o texto continuar legível.
                  </span>
                </div>

                <Alert tone={contraste.value >= 4.5 ? "ok" : "warn"} icon="eye">
                  <b>Leitura: {contraste.label.toLowerCase()}</b>
                  <p>
                    {contraste.value >= 7
                      ? "O texto e os botões ficam bem visíveis nas duas áreas."
                      : contraste.value >= 4.5
                        ? "Bom o suficiente para ler com conforto."
                        : "Essa cor é clarinha para texto. O DiskMind clareia ou escurece um pouco onde precisa."}
                  </p>
                </Alert>
              </div>
            </Card>

            <Card>
              <CardHead title="Forma e conforto" sub="Ajustes finos que valem para a aplicação toda" icon="sliders" />
              <div className="card__body" style={{ paddingTop: 6 }}>
                <SliderRow
                  label="Tom do fundo"
                  hint="mais suave ↔ mais denso"
                  value={look.surface}
                  onChange={(v) => setLook({ surface: v })}
                  display={`${look.surface}%`}
                />
                <SliderRow
                  label="Cantos"
                  hint="retos ↔ arredondados"
                  value={look.radius}
                  onChange={(v) => setLook({ radius: v })}
                  display={`${look.radius}%`}
                />
                <SliderRow
                  label="Contornos"
                  hint="discretos ↔ marcados"
                  value={look.borders}
                  onChange={(v) => setLook({ borders: v })}
                  display={`${look.borders}%`}
                />
                <SliderRow
                  label="Tamanho do texto"
                  hint="conforto de leitura"
                  value={look.textScale}
                  min={90}
                  max={115}
                  onChange={(v) => setLook({ textScale: v })}
                  display={`${look.textScale}%`}
                />
                <div className="row-gap" style={{ justifyContent: "space-between", paddingTop: 10 }}>
                  <div>
                    <div className="small" style={{ fontWeight: 600 }}>Animações suaves</div>
                    <div className="tiny muted">Desligue para a interface ficar mais direta</div>
                  </div>
                  <Switch checked={look.motion} onChange={(v) => setLook({ motion: v })} />
                </div>
              </div>
            </Card>
          </div>

          {/* prévia ao vivo */}
          <div className="stack" style={{ gap: "var(--sp-4)", position: "sticky", top: 0 }}>
            <Card>
              <CardHead title="Prévia" sub="É assim que vai ficar" icon="eye" />
              <div className="card__body">
                <div className="preview-mini">
                  <div className="preview-mini__bar">
                    <span className="preview-mini__dot" style={{ background: "var(--primary)" }} />
                    <span className="preview-mini__dot" style={{ background: "var(--ok)" }} />
                    <span className="preview-mini__dot" style={{ background: "var(--warn)" }} />
                    <span
                      className="tiny"
                      style={{ marginLeft: "auto", color: "var(--text-faint)" }}
                    >
                      DiskMind
                    </span>
                  </div>
                  <div className="preview-mini__body">
                    <div className="preview-mini__rail">
                      <span />
                      <span />
                      <span />
                      <span />
                    </div>
                    <div className="preview-mini__content">
                      <div className="preview-mini__title" />
                      <div className="preview-mini__card">
                        <div className="preview-mini__line" style={{ width: "72%" }} />
                        <div className="preview-mini__line" style={{ width: "46%" }} />
                        <div className="row-gap" style={{ gap: 5, marginTop: 2 }}>
                          <span className="preview-mini__btn">Ação</span>
                          <span className="preview-mini__btn preview-mini__btn--ghost">Outra</span>
                        </div>
                      </div>
                      <div className="row-gap" style={{ gap: 4 }}>
                        <span
                          className="preview-mini__dot"
                          style={{ background: "var(--primary)", width: 6, height: 6 }}
                        />
                        <div className="preview-mini__line" style={{ flex: 1, width: "auto" }} />
                      </div>
                      <div className="row-gap" style={{ gap: 4 }}>
                        <span
                          className="preview-mini__dot"
                          style={{ background: "var(--ok)", width: 6, height: 6 }}
                        />
                        <div className="preview-mini__line" style={{ flex: 1, width: "auto" }} />
                      </div>
                    </div>
                  </div>
                </div>
                <div className="row-gap" style={{ marginTop: 12 }}>
                  <span className="badge badge--primary">Destaque</span>
                  <span className="badge badge--ok">Confirmado</span>
                  <span className="badge badge--warn">Estimado</span>
                  <span className="badge">Neutro</span>
                </div>
              </div>
            </Card>

            <Card>
              <CardHead title="Cores dos assuntos" icon="tags" />
              <div className="card__body" style={{ display: "grid", gap: 10 }}>
                <p className="small muted" style={{ margin: 0 }}>
                  Cada assunto tem a sua cor e ela acompanha os arquivos por toda a aplicação.
                </p>
                <div className="chips">
                  {categoriasComCor(categoryColors).slice(0, 6).map((c) => (
                    <span key={c.id} className="chip" style={{ cursor: "default" }}>
                      <span className="swatch" style={{ background: c.color }} />
                      {c.name}
                    </span>
                  ))}
                </div>
                <button className="btn btn--quiet" onClick={() => setTab("assuntos")}>
                  <Icon name="palette" size={14} /> Escolher cores dos assuntos
                </button>
              </div>
            </Card>
          </div>
        </div>
      ) : (
        <Card>
          <CardHead
            title="Cores dos assuntos"
            sub="Escolha a cor e o ícone de cada assunto. Vale só para você."
            icon="tags"
            actions={
              <button className="btn btn--sm btn--quiet" onClick={() => { setTab("cores"); go("assuntos"); }}>
                <Icon name="plus" size={13} /> Criar novo assunto
              </button>
            }
          />
          <div className="card__body" style={{ paddingTop: 4 }}>
            {CATEGORIAS.map((cat) => {
              const chosen = categoryColors[cat.id] ?? { ...DEFAULT_CATEGORY_COLORS[cat.id] };
              const color = chosen?.color ?? "#8ba4bc";
              const icon = (chosen?.icon ?? "folder") as IconName;
              return (
                <div className="subject-row" key={cat.id}>
                  <button
                    className="subject-row__icon"
                    style={{ background: `${color}22`, color, borderColor: `${color}55` }}
                    title="Trocar o ícone"
                    onClick={() => setIconFor(iconFor === cat.id ? null : cat.id)}
                  >
                    <Icon name={icon} size={15} />
                  </button>
                  <div className="subject-row__name">
                    {cat.name}
                    <div className="tiny faint" style={{ fontWeight: 400 }}>
                      {cat.count.toLocaleString("pt-BR")} arquivos
                    </div>
                  </div>
                  <div className="row-gap" style={{ gap: 4 }}>
                    {CATEGORY_PALETTE.slice(0, 5).map((c) => (
                      <button
                        key={c}
                        onClick={() => setCategoryColor(cat.id, c)}
                        aria-label={`Usar ${c}`}
                        style={{
                          width: 18,
                          height: 18,
                          borderRadius: 5,
                          background: c,
                          border:
                            normalizeHex(color) === c
                              ? "2px solid var(--text)"
                              : "1px solid var(--border)",
                        }}
                      />
                    ))}
                  </div>
                  <input
                    className="subject-row__picker"
                    type="color"
                    value={color}
                    onChange={(e) => setCategoryColor(cat.id, e.target.value)}
                    aria-label={`Cor de ${cat.name}`}
                  />
                  <button
                    className="btn btn--ghost btn--sm"
                    onClick={() => resetCategory(cat.id)}
                    title="Voltar à cor original"
                    aria-label={`Voltar à cor original de ${cat.name}`}
                  >
                    <Icon name="undo" size={13} />
                  </button>
                  <span className="swatch" style={{ background: color, width: 10, height: 10 }} />
                </div>
              );
            })}
          </div>
        </Card>
      )}

      {iconFor && (
        <div className="modal-backdrop" onClick={() => setIconFor(null)}>
          <div className="modal" style={{ width: "min(440px, 100%)" }} onClick={(e) => e.stopPropagation()}>
            <div className="modal__head">
              <span className="modal__icon" style={{ background: "var(--primary-soft)", color: "var(--primary)" }}>
                <Icon name="tags" size={19} />
              </span>
              <div>
                <h2>Escolha um ícone</h2>
                <p>{CATEGORIAS.find((c) => c.id === iconFor)?.name}</p>
              </div>
            </div>
            <div className="modal__body">
              <div
                style={{
                  display: "grid",
                  gridTemplateColumns: "repeat(auto-fill, minmax(52px, 1fr))",
                  gap: 6,
                }}
              >
                {CATEGORY_ICONS.map((ic) => (
                  <button
                    key={ic}
                    className="btn btn--quiet"
                    style={{ height: 44, flexDirection: "column", gap: 2 }}
                    onClick={() => {
                      setCategoryIcon(iconFor, ic);
                      setIconFor(null);
                    }}
                    title={ICON_LABELS[ic] ?? ic}
                  >
                    <Icon name={ic as IconName} size={16} />
                  </button>
                ))}
              </div>
            </div>
            <div className="modal__foot">
              <button className="btn btn--ghost" onClick={() => setIconFor(null)}>
                Fechar
              </button>
            </div>
          </div>
        </div>
      )}

      {confirmReset && (
        <ConfirmDialog
          tone="warn"
          icon="undo"
          title="Voltar tudo ao padrão?"
          subtitle="As cores, o tom do fundo, os cantos e as cores dos assuntos voltam ao original."
          confirmLabel="Voltar ao padrão"
          bullets={[
            "Nenhum arquivo seu é alterado.",
            "Você pode escolher tudo de novo depois.",
          ]}
          onCancel={() => setConfirmReset(false)}
          onConfirm={() => {
            resetAll();
            setConfirmReset(false);
            toast({ tone: "ok", title: "Tudo de volta ao padrão", body: "Você pode personalizar outra vez quando quiser." });
          }}
        />
      )}
    </div>
  );
}

function SliderRow({
  label,
  hint,
  value,
  onChange,
  display,
  min = 0,
  max = 100,
}: {
  label: string;
  hint: string;
  value: number;
  onChange: (v: number) => void;
  display: string;
  min?: number;
  max?: number;
}) {
  return (
    <label className="slider-row">
      <span className="slider-row__label">
        {label}
        <small>{hint}</small>
      </span>
      <input
        type="range"
        min={min}
        max={max}
        value={value}
        onChange={(e) => onChange(Number(e.target.value))}
      />
      <span className="slider-row__value">{display}</span>
    </label>
  );
}

function ModeCard({
  active,
  disabled,
  onClick,
  title,
  desc,
  variant,
}: {
  active: boolean;
  disabled?: boolean;
  onClick: () => void;
  title: string;
  desc: string;
  variant: "claro" | "escuro";
}) {
  return (
    <button
      className="card"
      onClick={onClick}
      aria-pressed={active}
      disabled={disabled}
      style={{
        padding: 0,
        overflow: "hidden",
        textAlign: "left",
        borderColor: active ? "var(--primary)" : undefined,
        boxShadow: active ? "var(--focus-ring)" : undefined,
        opacity: disabled ? 0.55 : 1,
      }}
    >
      <div
        style={{
          height: 62,
          padding: 8,
          display: "grid",
          gap: 5,
          alignContent: "start",
          background: variant === "claro" ? "#f4f8fd" : "#0b0b0d",
          borderBottom: "1px solid var(--border)",
        }}
      >
        <span
          style={{
            height: 7,
            width: "42%",
            borderRadius: 4,
            background: "var(--primary)",
          }}
        />
        <span
          style={{
            height: 14,
            borderRadius: 5,
            background: variant === "claro" ? "#ffffff" : "#17171b",
            border: `1px solid ${variant === "claro" ? "#dde7f2" : "#26262d"}`,
          }}
        />
        <span
          style={{
            height: 6,
            width: "66%",
            borderRadius: 3,
            background: variant === "claro" ? "#c9dcef" : "#2c2c34",
          }}
        />
      </div>
      <div style={{ padding: "9px 11px" }}>
        <div className="row-gap" style={{ justifyContent: "space-between" }}>
          <b className="small">{title}</b>
          {active && <Icon name="check-circle" size={13} style={{ color: "var(--primary)" }} />}
        </div>
        <span className="tiny muted">{desc}</span>
      </div>
    </button>
  );
}
