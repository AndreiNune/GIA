import { useEffect, useState } from "react";
import { Icon, type IconName } from "./Icons";

export interface ConfirmDialogProps {
  title: string;
  subtitle?: string;
  icon?: IconName;
  tone?: "danger" | "primary" | "warn";
  confirmLabel: string;
  /** se definido, exige digitar a palavra (ações destrutivas) */
  confirmWord?: string;
  bullets?: string[];
  children?: React.ReactNode;
  onCancel: () => void;
  onConfirm: () => void;
}

const toneColor = {
  danger: { bg: "var(--danger-soft)", fg: "var(--danger)" },
  warn: { bg: "var(--warn-soft)", fg: "var(--warn)" },
  primary: { bg: "var(--primary-soft)", fg: "var(--primary)" },
};

export function ConfirmDialog({
  title,
  subtitle,
  icon = "alert",
  tone = "primary",
  confirmLabel,
  confirmWord,
  bullets,
  children,
  onCancel,
  onConfirm,
}: ConfirmDialogProps) {
  const [typed, setTyped] = useState("");
  const blocked = !!confirmWord && typed.trim().toUpperCase() !== confirmWord.toUpperCase();

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onCancel]);

  return (
    <div className="modal-backdrop" onClick={onCancel}>
      <div
        className="modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="confirm-title"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="modal__head">
          <span
            className="modal__icon"
            style={{ background: toneColor[tone].bg, color: toneColor[tone].fg }}
          >
            <Icon name={icon} size={20} />
          </span>
          <div style={{ minWidth: 0 }}>
            <h2 id="confirm-title">{title}</h2>
            {subtitle && <p>{subtitle}</p>}
          </div>
        </div>

        <div className="modal__body">
          {bullets && bullets.length > 0 && (
            <ul className="stack" style={{ listStyle: "none", padding: 0, margin: 0, gap: 8 }}>
              {bullets.map((b) => (
                <li key={b} style={{ display: "flex", gap: 9, fontSize: "var(--fs-sm)", color: "var(--text-soft)" }}>
                  <Icon
                    name="chevron-right"
                    size={13}
                    style={{ color: toneColor[tone].fg, flex: "none", marginTop: 3 }}
                  />
                  <span>{b}</span>
                </li>
              ))}
            </ul>
          )}
          {children}

          {confirmWord && (
            <div className="field">
              <label className="field__label" htmlFor="confirm-word">
                Digite <span className="mono" style={{ color: toneColor[tone].fg }}>{confirmWord}</span> para
                continuar
              </label>
              <input
                id="confirm-word"
                className="input confirm-input"
                value={typed}
                autoFocus
                placeholder={confirmWord}
                onChange={(e) => setTyped(e.target.value)}
                onKeyDown={(e) => {
                  if (e.key === "Enter" && !blocked) onConfirm();
                }}
              />
              <span className="field__hint">
                Confirmação em duas etapas: o texto fixo acima é a explicação; digitar aqui é a sua
                autorização.
              </span>
            </div>
          )}
        </div>

        <div className="modal__foot">
          <button className="btn btn--ghost" onClick={onCancel}>
            Cancelar
          </button>
          <button
            className={`btn ${tone === "danger" ? "btn--danger" : "btn--primary"}`}
            disabled={blocked}
            onClick={onConfirm}
          >
            {confirmLabel}
          </button>
        </div>
      </div>
    </div>
  );
}
