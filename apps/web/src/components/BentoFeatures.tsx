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
    num: "01",
    icon: Layers,
    title: "Any Project Type, Auto-Detected",
    desc: "Inspects compose.yaml, package.json, Cargo.toml, pyproject.toml, go.mod, or Makefile and configures runtime commands, ports, and excludes automatically.",
    span: "md:col-span-2",
    tag: "Compose · Node · Python · Rust · Go",
  },
  {
    num: "02",
    icon: Laptop,
    title: "Windows & Linux Native",
    desc: "Native Tauri 2 desktop client on Windows 10/11 and Linux. Uses rsync on Linux and falls back seamlessly to tar-over-SSH on Windows OpenSSH.",
    span: "",
    tag: "Cross-platform",
  },
  {
    num: "03",
    icon: ShieldCheck,
    title: "Zero Open Runner Ports",
    desc: "anyspace-runner is invoked on demand over SSH using length-prefixed JSON frames on stdin/stdout. No exposed HTTP daemons on your server.",
    span: "",
    tag: "Framed stdio",
  },
  {
    num: "04",
    icon: Network,
    title: "Self-Healing SSH Tunnels",
    desc: "Local port forwards (-L) are tracked per session, torn down cleanly on disconnect, and automatically restored with jittered backoff after network drops.",
    span: "",
    tag: "Auto-reconnect",
  },
  {
    num: "05",
    icon: KeyRound,
    title: "Vault-Backed Resource Catalog",
    desc: "Manage S3 buckets, SSH keys, Git repos, cloud credentials, and cron jobs in ~/.anyspace/secrets with 0600 permissions and secret:// redaction.",
    span: "",
    tag: "Encrypted at rest",
  },
  {
    num: "06",
    icon: FolderSync,
    title: "Safe One-Way Sync & Excludes",
    desc: ".git and .env are forcibly excluded. Remote --delete is disabled by default and requires explicit confirmation—never lose server state by accident.",
    span: "md:col-span-2",
    tag: "Non-destructive default",
  },
  {
    num: "07",
    icon: Cpu,
    title: "MCP Ready for AI Agents",
    desc: "Built-in Model Context Protocol (MCP) stdio & HTTP adapter so Cursor, Claude, and CLI agents can inspect diagnostics and manage workspaces.",
    span: "",
    tag: "stdio + HTTP",
  },
];

export function BentoFeatures() {
  return (
    <section id="features" className="mx-auto max-w-7xl px-6 py-24">
      <div className="mb-14 flex flex-col justify-between gap-6 border-b border-stone-200 pb-8 md:flex-row md:items-end">
        <div className="max-w-2xl">
          <span className="font-mono text-xs font-semibold uppercase tracking-widest text-blue-600">
            Platform Capabilities
          </span>
          <h2 className="mt-3 text-3xl font-bold tracking-tight text-[#111318] sm:text-4xl">
            Everything required to run real workloads on your own hardware.
          </h2>
        </div>
        <p className="max-w-sm text-sm text-stone-600">
          Written in Rust and TypeScript for deterministic behavior, low memory
          overhead, and zero vendor lock-in.
        </p>
      </div>

      <div className="grid gap-px overflow-hidden rounded-2xl border border-stone-200 bg-stone-200 md:grid-cols-3">
        {FEATURES.map((f, i) => {
          const Icon = f.icon;
          return (
            <motion.div
              key={f.title}
              initial={{ opacity: 0, y: 12 }}
              whileInView={{ opacity: 1, y: 0 }}
              viewport={{ once: true, amount: 0.15 }}
              transition={{ duration: 0.35, delay: i * 0.04 }}
              className={`flex flex-col justify-between bg-white p-7 transition hover:bg-stone-50/70 ${f.span}`}
            >
              <div>
                <div className="mb-5 flex items-center justify-between">
                  <span className="inline-flex h-9 w-9 items-center justify-center rounded-lg border border-stone-200 bg-stone-50 text-[#111318]">
                    <Icon className="h-4 w-4 text-blue-600" />
                  </span>
                  <span className="font-mono text-xs font-medium text-stone-400">
                    {f.num}
                  </span>
                </div>
                <h3 className="text-base font-bold text-[#111318]">{f.title}</h3>
                <p className="mt-2 text-sm leading-relaxed text-stone-600">
                  {f.desc}
                </p>
              </div>
              <div className="mt-6 pt-3">
                <span className="inline-block rounded-md border border-stone-200 bg-stone-50 px-2.5 py-0.5 font-mono text-[11px] font-medium text-stone-600">
                  {f.tag}
                </span>
              </div>
            </motion.div>
          );
        })}
      </div>
    </section>
  );
}
