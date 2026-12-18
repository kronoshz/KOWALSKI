import { useId, type ReactNode } from "react";
import { useStore } from "../app/store";

/** Uma linha de ajuste: nome e explicação à esquerda, o controle à direita. */
export function Row({ label, about, children, warn }: { label: string; about?: ReactNode; children: ReactNode; warn?: ReactNode }) {
  const id = useId();
  return (
    <div className="row" role="group" aria-labelledby={id}>
      <div className="row__text">
        <span className="row__label" id={id}>{label}</span>
        {about && <span className="row__about">{about}</span>}
        {warn && <span className="row__warn">{warn}</span>}
      </div>
      <div className="row__control">{children}</div>
    </div>
  );
}

export function Segmented<T extends string | number>({
  value,
  options,
  onChange,
  label,
  disabled,
}: {
  value: T;
  options: { value: T; text: string }[];
  onChange: (value: T) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <div className="segmented" role="radiogroup" aria-label={label}>
      {options.map((o) => (
        <button
          key={String(o.value)}
          type="button"
          role="radio"
          aria-checked={o.value === value}
          className={o.value === value ? "is-on" : undefined}
          disabled={disabled}
          onClick={() => onChange(o.value)}
        >
          {o.text}
        </button>
      ))}
    </div>
  );
}

export function Toggle({ checked, onChange, label, disabled }: { checked: boolean; onChange: (v: boolean) => void; label: string; disabled?: boolean }) {
  const { t } = useStore();
  return (
    <button type="button" role="switch" aria-checked={checked} aria-label={label} className="toggle" disabled={disabled} onClick={() => onChange(!checked)}>
      <span className="toggle__knob" />
      <span className="toggle__text">{checked ? t("Ligado", "On") : t("Desligado", "Off")}</span>
    </button>
  );
}

export function Select({
  value,
  options,
  onChange,
  label,
  disabled,
}: {
  value: string;
  options: { value: string; text: string }[];
  onChange: (v: string) => void;
  label: string;
  disabled?: boolean;
}) {
  return (
    <select className="select" value={value} aria-label={label} disabled={disabled} onChange={(e) => onChange(e.target.value)}>
      {options.map((o) => (
        <option key={o.value} value={o.value}>{o.text}</option>
      ))}
    </select>
  );
}
