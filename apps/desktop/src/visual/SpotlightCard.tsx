import { motion } from "framer-motion";
import type { ReactNode } from "react";

type Props = {
  title: string;
  children: ReactNode;
  className?: string;
};

export function SpotlightCard({ title, children, className = "" }: Props) {
  return (
    <motion.section
      className={`relative overflow-hidden rounded-xl border border-slate-700/60 bg-panel p-4 shadow-lg ${className}`}
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.25 }}
    >
      <div
        className="pointer-events-none absolute -top-24 left-1/2 h-48 w-48 -translate-x-1/2 rounded-full bg-accent/10 blur-3xl"
        aria-hidden
      />
      <h2 className="mb-3 text-sm font-medium uppercase tracking-wide text-accent">
        {title}
      </h2>
      {children}
    </motion.section>
  );
}
