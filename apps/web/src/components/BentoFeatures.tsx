"use client";

import { motion } from "framer-motion";
import {
  Cpu,
  FolderSync,
  KeyRound,
  Layers,
  Laptop,
  Network,
  ShieldCheck,
} from "lucide-react";

const FEATURES = [
  {
    icon: Layers,
    title: "Any Project Type, Auto-Detected",
    desc: "Point Anyspace at any local directory. It inspects compose.yaml, package.json, Cargo.toml, pyproject.toml, go.mod, or Makefile and configures runtime commands, ports, and excludes automatically.",
    span: "md:col-span-2",
    accent: "text-emerald-400",
  },
  {
    icon: Laptop,
    title: "Windows & Linux Native",
    desc: "Native Tauri 2 desktop client on Windows 10/11 and Linux. Uses rsync where available and falls back seamlessly to tar-over-SSH on Windows OpenSSH.",
    span: "",
    accent: "text-sky-400",
  },
  {
    icon: ShieldCheck,
    title: "Zero Open Runner Ports",
    desc: "anyspace-runner is invoked on demand over SSH using length-prefixed JSON frames on stdin/stdout. No exposed HTTP daemons on your server.",
    span: "",
    accent: "text-emerald-400",
  },
  {
    icon: Network,
    title: "Self-Healing SSH Tunnels",
    desc: "Local port forwards (-L) are tracked per session, torn down cleanly on disconnect, and automatically restored with jittered backoff after network drops.",
    span: "",
    accent: "text-amber-400",
  },
  {
    icon: KeyRound,
    title: "Vault-Backed Resource Catalog",
    desc: "Manage S3 buckets, SSH keys, Git repos, cloud credentials, and cron jobs in ~/.anyspace/secrets with 0600 permissions and secret:// redaction.",
    span: "",
    accent: "text-purple-400",
  },
  {
    icon: FolderSync,
    title: "Safe One-Way Sync & Excludes",
    desc: ".git and .env are forcibly excluded. Remote --delete is disabled by default and requires explicit confirmation—never lose server state by accident.",
    span: "md:col-span-2",
    accent: "text-sky-400",
  },
  {
    icon: Cpu,
    title: "MCP Ready for AI Agents",
    desc: "Includes a built-in Model Context Protocol (MCP) stdio & HTTP adapter so Cursor, Claude, and CLI agents can inspect diagnostics and manage workspaces.",
    span: "",
    accent: "text-emerald-400",
  },
];

export function BentoFeatures() {
  return (
    <section id="features" className="mx-auto max-w-7xl px-6 py-24">
      <div className="mb-14 max-w-2xl">
        <span className="text-xs font-semibold uppercase tracking-widest text-emerald-400">
          Platform Capabilities
        </span>
        <h2 className="mt-3 text-3xl font-bold tracking-tight text-white sm:text-4xl">
          Everything you need to run real workloads on your own hardware.
        </h2>
        <p className="mt-3 text-base text-slate-400">
          Built in Rust and TypeScript for speed, predictability, and zero vendor lock-in.
        </p>
      </div>

      <div className="grid gap-4 md:grid-cols-3">
        {FEATURES.map((f, i) => {
          const Icon = f.icon;
          return (
            <motion.div
              key={f.title}
              initial={{ opacity: 0, y: 16 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.2 }}
              transition={{ duration: 0.4, delay: i * 0.05 }}
              className={`group rounded-2xl border border-slate-800/80 bg-[#0b1018]/80 p-6 transition hover:border-slate-700 hover:bg-[#0e1520] ${f.span}`}
            >
              <div className="mb-4 inline-flex h-10 w-10 items-center justify-center rounded-xl border border-slate-800 bg-slate-900/90">
                <Icon className={`h-5 w-5 ${f.accent}`} />
              </div>
              <h3 className="text-base font-semibold text-white">{f.title}</h3>
              <p className="mt-2 text-sm leading-relaxed text-slate-400">
                {f.desc}
              </p>
            </motion.div>
          );
        })}
      </div>
    </section>
  );
}
