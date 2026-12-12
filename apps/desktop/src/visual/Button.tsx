import type { ButtonHTMLAttributes } from "react";

type Props = ButtonHTMLAttributes<HTMLButtonElement> & {
  variant?: "primary" | "ghost" | "danger";
};

export function Button({ variant = "ghost", className = "", ...props }: Props) {
  const base =
    variant === "primary"
      ? "rounded-md bg-accent/20 px-3 py-1.5 text-sm text-accent hover:bg-accent/30 disabled:opacity-50"
      : variant === "danger"
        ? "rounded-md bg-rose-500/20 border border-rose-500/40 px-3 py-1.5 text-sm text-rose-300 hover:bg-rose-500/30 disabled:opacity-50"
        : "rounded-md border border-slate-600 px-3 py-1.5 text-sm hover:border-slate-500 disabled:opacity-50";
  return <button type="button" className={`${base} ${className}`} {...props} />;
}
