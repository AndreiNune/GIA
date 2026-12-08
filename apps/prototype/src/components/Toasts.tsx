import { useStore } from "../lib/store";
import { Icon, type IconName } from "./Icons";

const icons: Record<string, IconName> = {
  ok: "check-circle",
  warn: "alert",
  danger: "x-circle",
  info: "info",
};

export function Toasts() {
  const { toasts, dismissToast } = useStore();
  if (toasts.length === 0) return null;

  return (
    <div className="toasts" role="status" aria-live="polite">
      {toasts.map((t) => (
        <div key={t.id} className={`toast toast--${t.tone}`}>
          <span className="toast__icon">
            <Icon name={icons[t.tone]} size={16} />
          </span>
          <div style={{ minWidth: 0, flex: 1 }}>
            <b>{t.title}</b>
            {t.body && <p>{t.body}</p>}
          </div>
          <button
            className="btn btn--ghost btn--icon btn--sm"
            onClick={() => dismissToast(t.id)}
            aria-label="Fechar aviso"
          >
            <Icon name="x" size={13} />
          </button>
        </div>
      ))}
    </div>
  );
}
