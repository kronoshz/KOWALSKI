import type { ReactNode } from "react";

type StatusBadgeProps = {
  children: ReactNode;
  tone?: "muted" | "violet" | "amber";
  dot?: boolean;
};

export function StatusBadge({ children, tone = "muted", dot = false }: StatusBadgeProps) {
  return (
    <span className={`status-badge status-badge--${tone}`}>
      {dot && <span className="status-badge__dot" />}
      {children}
    </span>
  );
}

