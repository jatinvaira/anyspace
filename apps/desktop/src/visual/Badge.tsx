import type { ReactNode } from "react";

type Props = { children: ReactNode; tone?: "ok" | "warn" | "muted" };

export function Badge({ children, tone = "muted" }: Props) {
  const colors =
    tone === "ok"
      ? "bg-emerald-500/20 text-emerald-300"
      : tone === "warn"
        ? "bg-amber-500/20 text-amber-300"
        : "bg-slate-700 text-slate-300";
  return (
    <span className={`rounded-full px-2 py-0.5 text-xs ${colors}`}>{children}</span>
  );
}
