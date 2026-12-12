"use client";

import { motion } from "framer-motion";
import {
  Activity,
  CheckCircle2,
  FolderSync,
  Lock,
  Play,
  Server,
  Wifi,
} from "lucide-react";
import { useState } from "react";

type Preset = {
  id: string;
  label: string;
  runtime: string;
  cmd: string;
  port: string;
  excludes: string;
  cpu: string;
  mem: string;
  syncMethod: string;
  logs: string[];
};

const PRESETS: Preset[] = [
  {
    id: "compose",
    label: "Docker Compose",
    runtime: "compose (docker-compose.yml)",
    cmd: "docker compose up -d",
    port: "127.0.0.1:8080 → remote:8080",
    excludes: ".git, .env, node_modules",
    cpu: "18.4%",
    mem: "1.4 / 8.0 GB",
    syncMethod: "rsync -az --partial",
    logs: [
      "[runner] detected compose.yaml in ~/anyspace/acme-api",
      "[runner] container acme-api-web-1 healthy (0.4s)",
      "[tunnel] forwarding 127.0.0.1:8080 -> 127.0.0.1:8080",
    ],
  },
  {
    id: "node",
    label: "Node.js / Vite",
    runtime: "process (auto-detected)",
    cmd: "npm install && npm run dev -- --host 0.0.0.0",
    port: "127.0.0.1:5173 → remote:5173",
    excludes: ".git, .env, node_modules, dist",
    cpu: "12.1%",
    mem: "640 MB / 8.0 GB",
    syncMethod: "tar-over-ssh (Windows OpenSSH)",
    logs: [
      "[sync] tar-ssh: transferred 428 KB (skipped node_modules)",
      "[runner] spawned PID 19482 -> .anyspace.log",
      "[vite] ready in 312 ms -> http://0.0.0.0:5173",
    ],
  },
  {
    id: "python",
    label: "Python / Django",
    runtime: "process (auto-detected)",
    cmd: "python3 manage.py runserver 0.0.0.0:8000",
    port: "127.0.0.1:8000 → remote:8000",
    excludes: ".git, .env, .venv, __pycache__",
    cpu: "9.8%",
    mem: "410 MB / 8.0 GB",
    syncMethod: "rsync -az --checksum",
    logs: [
      "[diagnose] host_key_trusted: SHA256:k9X... ok",
      "[runner] spawned PID 22104 in ~/anyspace/ml-api",
      "[django] Starting development server at http://0.0.0.0:8000/",
    ],
  },
  {
    id: "rust",
    label: "Rust / Cargo",
    runtime: "process (Cargo.toml)",
    cmd: "cargo run --release",
    port: "127.0.0.1:8080 → remote:8080",
    excludes: ".git, .env, target",
    cpu: "41.2%",
    mem: "1.1 / 8.0 GB",
    syncMethod: "rsync -az --partial",
    logs: [
      "[sync] pushed 14 modified .rs files (target excluded)",
      "[runner] compiling release binary on remote host",
      "[server] listening on 0.0.0.0:8080",
    ],
  },
];

export function WorkspaceMockup() {
  const [active, setActive] = useState<string>("compose");
  const preset = PRESETS.find((p) => p.id === active) ?? PRESETS[0];

  return (
    <motion.div
      initial={{ opacity: 0, y: 24 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.6, delay: 0.15 }}
      className="mx-auto mt-14 max-w-5xl overflow-hidden rounded-2xl border border-slate-800/90 bg-[#0b1018]/95 shadow-[0_30px_100px_-20px_rgba(16,185,129,0.2)]"
    >
      {/* Window chrome */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-slate-800/80 bg-[#0e141f] px-4 py-3">
        <div className="flex items-center gap-2">
          <span className="h-3 w-3 rounded-full bg-rose-500/70" />
          <span className="h-3 w-3 rounded-full bg-amber-400/70" />
          <span className="h-3 w-3 rounded-full bg-emerald-400/70" />
          <span className="ml-2 font-mono text-xs text-slate-400">
            Anyspace Desktop · 127.0.0.1:9477
          </span>
        </div>
        <div className="flex flex-wrap gap-1.5">
          {PRESETS.map((p) => (
            <button
              key={p.id}
              type="button"
              onClick={() => setActive(p.id)}
              className={`rounded-md px-2.5 py-1 text-xs font-medium transition ${
                active === p.id
                  ? "bg-emerald-400/15 text-emerald-300 ring-1 ring-emerald-400/40"
                  : "text-slate-400 hover:bg-slate-800/80 hover:text-slate-200"
              }`}
            >
              {p.label}
            </button>
          ))}
        </div>
      </div>

      {/* App body */}
      <div className="grid md:grid-cols-[220px_1fr]">
        {/* Sidebar */}
        <div className="hidden border-r border-slate-800/80 bg-[#090d14] p-4 md:block">
          <div className="mb-4 text-[10px] font-semibold uppercase tracking-wider text-slate-500">
            Active Workspace
          </div>
          <div className="mb-5 rounded-lg border border-slate-800 bg-slate-900/70 px-3 py-2 text-xs font-medium text-white">
            prod-linux-dev
          </div>
          <div className="space-y-1 text-xs">
            {[
              "Connection",
              "Runtime",
              "Sync",
              "Tunnels",
              "Telemetry",
              "Logs",
              "Resources",
            ].map((item, idx) => (
              <div
                key={item}
                className={`rounded-md px-2.5 py-1.5 ${
                  idx === 1
                    ? "bg-emerald-400/10 font-medium text-emerald-300"
                    : "text-slate-400"
                }`}
              >
                {item}
              </div>
            ))}
          </div>
        </div>

        {/* Main panels */}
        <div className="space-y-4 p-5 text-left">
          {/* Status bar */}
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-slate-800/80 bg-slate-900/50 px-4 py-2.5 text-xs">
            <div className="flex flex-wrap items-center gap-2">
              <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-400/10 px-2.5 py-0.5 font-medium text-emerald-300">
                <Wifi className="h-3 w-3" /> SSH connected
              </span>
              <span className="inline-flex items-center gap-1.5 rounded-full bg-emerald-400/10 px-2.5 py-0.5 font-medium text-emerald-300">
                <Play className="h-3 w-3" /> runtime running
              </span>
              <span className="rounded-full border border-slate-700 px-2.5 py-0.5 text-slate-300">
                {preset.runtime}
              </span>
            </div>
            <span className="inline-flex items-center gap-1 font-mono text-[11px] text-slate-400">
              <Lock className="h-3 w-3 text-emerald-400" /> StrictHostKeyChecking
            </span>
          </div>

          {/* 3-col metrics */}
          <div className="grid gap-3 sm:grid-cols-3">
            <div className="rounded-xl border border-slate-800/80 bg-slate-900/40 p-3.5">
              <div className="flex items-center gap-2 text-xs text-slate-400">
                <Server className="h-3.5 w-3.5 text-emerald-400" />
                Forwarded Port
              </div>
              <div className="mt-1.5 font-mono text-xs text-slate-100">
                {preset.port}
              </div>
            </div>
            <div className="rounded-xl border border-slate-800/80 bg-slate-900/40 p-3.5">
              <div className="flex items-center gap-2 text-xs text-slate-400">
                <FolderSync className="h-3.5 w-3.5 text-sky-400" />
                Sync Engine
              </div>
              <div className="mt-1.5 font-mono text-xs text-slate-100">
                {preset.syncMethod}
              </div>
            </div>
            <div className="rounded-xl border border-slate-800/80 bg-slate-900/40 p-3.5">
              <div className="flex items-center gap-2 text-xs text-slate-400">
                <Activity className="h-3.5 w-3.5 text-amber-400" />
                Host Telemetry
              </div>
              <div className="mt-1.5 font-mono text-xs text-slate-100">
                CPU {preset.cpu} · RAM {preset.mem}
              </div>
            </div>
          </div>

          {/* Command & Logs */}
          <div className="rounded-xl border border-slate-800/80 bg-[#070a0f] p-4 font-mono text-xs">
            <div className="mb-2 flex items-center justify-between text-slate-500">
              <span>$ {preset.cmd}</span>
              <span className="inline-flex items-center gap-1 text-emerald-400">
                <CheckCircle2 className="h-3.5 w-3.5" /> Excludes: {preset.excludes}
              </span>
            </div>
            <div className="space-y-1 text-slate-300">
              {preset.logs.map((line, i) => (
                <div key={i} className="truncate">
                  {line}
                </div>
              ))}
            </div>
          </div>
        </div>
      </div>
    </motion.div>
  );
}
