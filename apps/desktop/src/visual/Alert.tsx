import type { ReactNode } from "react";

type Props = { children: ReactNode; tone?: "error" | "warn" | "info" };

export function Alert({ children, tone = "info" }: Props) {
  const colors =
    tone === "error"
      ? "text-red-400"
      : tone === "warn"
        ? "text-amber-400"
        : "text-slate-400";
  return <p className={`text-sm ${colors}`}>{children}</p>;
}
