import type { ReactNode } from "react";
import { Icon, type IconName } from "./Icons";
import { splitBytes } from "../lib/format";

/* ------------------------------------------------------------------ card */
export function Card({
  children,
  className = "",
  flat,
  style,
}: {
  children: ReactNode;
  className?: string;
  flat?: boolean;
  style?: React.CSSProperties;
}) {
  return (
    <section className={`card ${flat ? "card--flat" : ""} ${className}`} style={style}>
      {children}
    </section>
  );
}

export function CardHead({
  title,
  sub,
  icon,
  actions,
}: {
  title: ReactNode;
  sub?: ReactNode;
  icon?: IconName;
  actions?: ReactNode;
}) {
  return (
    <header className="card__head">
      {icon && (
        <span style={{ color: "var(--text-muted)", display: "grid", placeItems: "center" }}>
          <Icon name={icon} size={15} />
        </span>
      )}
      <div style={{ minWidth: 0 }}>
        <div className="card__title">{title}</div>
        {sub && <div className="card__sub">{sub}</div>}
      </div>
      {actions && <div className="card__actions">{actions}</div>}
    </header>
  );
}

/* ------------------------------------------------------------------- kpi */
export function Stat({
  label,
  bytes,
  value,
  unit,
  foot,
  icon,
  tone = "default",
}: {
  label: string;
  bytes?: number;
  value?: string;
  unit?: string;
  foot?: ReactNode;
  icon?: IconName;
  tone?: "default" | "primary" | "ok" | "warn";
}) {
  const parsed = bytes !== undefined ? splitBytes(bytes) : null;
  const colors: Record<string, string> = {
    default: "var(--text-muted)",
    primary: "var(--primary)",
    ok: "var(--ok)",
    warn: "var(--warn)",
  };
  return (
    <div className="card stat">
      <div className="stat__label" style={icon ? { color: colors[tone] } : undefined}>
        {icon && <Icon name={icon} size={13} />}
        {label}
      </div>
      <div className="stat__value">
        {parsed ? (
          <>
            {parsed.value} <small>{parsed.unit}</small>
          </>
        ) : (
          <>
            {value} {unit && <small>{unit}</small>}
          </>
        )}
      </div>
      {foot && <div className="stat__foot">{foot}</div>}
    </div>
  );
}

/* ------------------------------------------------------------------ bar */
export function Bar({
  value,
  tone,
  size,
  color,
}: {
  value: number; // 0..1
  tone?: "muted" | "ok" | "warn" | "danger";
  size?: "lg";
  /** cor livre (usada pelas cores dos assuntos escolhidas pelo usuário) */
  color?: string;
}) {
  return (
    <div className={`bar ${size === "lg" ? "bar--lg" : ""}`}>
      <div
        className={`bar__fill ${tone ? `bar__fill--${tone}` : ""}`}
        style={{
          width: `${Math.max(0, Math.min(1, value)) * 100}%`,
          ...(color ? { background: color } : null),
        }}
      />
    </div>
  );
}

/* ----------------------------------------------------------------- ring */
export function Ring({
  value,
  label,
  display,
  size = 168,
  tone = "brand",
}: {
  value: number;
  label: string;
  display?: string;
  size?: number;
  tone?: "brand" | "ok" | "warn";
}) {
  const r = 54;
  const c = 2 * Math.PI * r;
  const stroke =
    tone === "brand" ? "url(#ringGrad)" : tone === "ok" ? "var(--ok)" : "var(--warn)";
  return (
    <div className="ring" style={{ maxWidth: size }}>
      <svg viewBox="0 0 128 128">
        <defs>
          <linearGradient id="ringGrad" x1="0" y1="0" x2="1" y2="1">
            <stop offset="0%" stopColor="var(--brand-400)" />
            <stop offset="60%" stopColor="var(--primary)" />
            <stop offset="100%" stopColor="var(--brand-700)" />
          </linearGradient>
        </defs>
        <circle cx="64" cy="64" r={r} fill="none" stroke="var(--gauge-track)" strokeWidth="10" />
        <circle
          cx="64"
          cy="64"
          r={r}
          fill="none"
          stroke={stroke}
          strokeWidth="10"
          strokeLinecap="round"
          strokeDasharray={`${c * Math.min(1, value)} ${c}`}
          style={{ transition: "stroke-dasharray var(--dur-slow) var(--ease)" }}
        />
      </svg>
      <div className="ring__center">
        <span className="ring__value">{display ?? `${Math.round(value * 100)}%`}</span>
        <span className="ring__label">{label}</span>
      </div>
    </div>
  );
}

/* ---------------------------------------------------------------- empty */
export function Empty({
  icon = "file-search",
  title,
  hint,
  action,
}: {
  icon?: IconName;
  title: string;
  hint?: string;
  action?: ReactNode;
}) {
  return (
    <div className="empty">
      <div className="empty__icon">
        <Icon name={icon} size={24} />
      </div>
      <b>{title}</b>
      {hint && <span className="small" style={{ maxWidth: "44ch" }}>{hint}</span>}
      {action}
    </div>
  );
}

/* ---------------------------------------------------------------- alert */
export function Alert({
  tone = "info",
  icon,
  children,
}: {
  tone?: "info" | "warn" | "danger" | "ok";
  icon?: IconName;
  children: ReactNode;
}) {
  const defaultIcon: IconName =
    tone === "warn" ? "alert" : tone === "danger" ? "x-circle" : tone === "ok" ? "check-circle" : "info";
  return (
    <div className={`alert alert--${tone}`}>
      <span
        className="alert__icon"
        style={{
          color:
            tone === "warn"
              ? "var(--warn)"
              : tone === "danger"
                ? "var(--danger)"
                : tone === "ok"
                  ? "var(--ok)"
                  : "var(--primary)",
        }}
      >
        <Icon name={icon ?? defaultIcon} size={16} />
      </span>
      <div style={{ minWidth: 0 }}>{children}</div>
    </div>
  );
}

/* --------------------------------------------------------------- switch */
export function Switch({
  checked,
  onChange,
  label,
  id,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label?: string;
  id?: string;
}) {
  return (
    <label className="switch" htmlFor={id}>
      <input id={id} type="checkbox" checked={checked} onChange={(e) => onChange(e.target.checked)} />
      <span className="switch__track" />
      {label && <span>{label}</span>}
    </label>
  );
}

/* ------------------------------------------------------------------ step */
export function Stepper({
  steps,
  current,
}: {
  steps: string[];
  current: number; // índice do passo atual; <0 = tudo concluído
}) {
  return (
    <div className="stepper" aria-label="Etapas do plano">
      {steps.map((s, i) => {
        const state = i < current ? "done" : i === current ? "current" : "todo";
        return (
          <div key={s} style={{ display: "flex", alignItems: "center", gap: 8 }}>
            <div className="step" data-state={state}>
              <span className="step__n">
                {state === "done" ? <Icon name="check" size={10} strokeWidth={3} /> : i + 1}
              </span>
              {s}
            </div>
            {i < steps.length - 1 && <Icon name="chevron-right" size={13} className="step__arrow" />}
          </div>
        );
      })}
    </div>
  );
}

/* ------------------------------------------------------------- trust pill */
export function TrustPill({
  kind,
  label,
}: {
  kind: "verificado" | "estimado" | "admin";
  label?: string;
}) {
  const text =
    label ?? (kind === "verificado" ? "Verificado" : kind === "estimado" ? "Estimado" : "Admin nesta sessão");
  return (
    <span className={`trust-pill trust-pill--${kind}`}>
      <span className="trust-pill__dot" />
      {text}
    </span>
  );
}
