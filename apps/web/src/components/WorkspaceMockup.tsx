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
    runtime: "compose · docker-compose.yml",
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
    runtime: "process · auto-detected",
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
    runtime: "process · auto-detected",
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
    runtime: "process · Cargo.toml",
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
      initial={{ opacity: 0, y: 20 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.5, delay: 0.1 }}
      className="mx-auto mt-14 max-w-5xl overflow-hidden rounded-2xl border border-stone-300/90 bg-white shadow-[0_28px_70px_-20px_rgba(17,19,24,0.16)]"
    >
      {/* Window chrome */}
      <div className="flex flex-wrap items-center justify-between gap-3 border-b border-stone-200 bg-stone-50 px-4 py-3">
        <div className="flex items-center gap-2">
          <span className="h-3 w-3 rounded-full bg-stone-300" />
          <span className="h-3 w-3 rounded-full bg-stone-300" />
          <span className="h-3 w-3 rounded-full bg-stone-300" />
          <span className="ml-2 font-mono text-xs text-stone-500">
            anyspace-desktop · 127.0.0.1:9477
          </span>
        </div>
        <div className="flex flex-wrap gap-1">
          {PRESETS.map((p) => (
            <button
              key={p.id}
              type="button"
              onClick={() => setActive(p.id)}
              className={`rounded-md px-2.5 py-1 text-xs font-semibold transition ${
                active === p.id
                  ? "bg-[#111318] text-white"
                  : "text-stone-600 hover:bg-stone-200/70 hover:text-[#111318]"
              }`}
            >
              {p.label}
            </button>
          ))}
        </div>
      </div>

      {/* App body */}
      <div className="grid md:grid-cols-[210px_1fr]">
        {/* Sidebar */}
        <div className="hidden border-r border-stone-200 bg-stone-50/60 p-4 text-left md:block">
          <div className="mb-2 text-[10px] font-bold uppercase tracking-wider text-stone-400">
            Workspace
          </div>
          <div className="mb-5 rounded-lg border border-stone-200 bg-white px-3 py-2 font-mono text-xs font-semibold text-[#111318] shadow-xs">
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
                className={`rounded-md px-2.5 py-1.5 font-medium ${
                  idx === 1
                    ? "bg-blue-600/10 text-blue-700"
                    : "text-stone-500"
                }`}
              >
                {item}
              </div>
            ))}
          </div>
        </div>

        {/* Main panels */}
        <div className="min-w-0 space-y-4 bg-white p-4 text-left sm:p-5">
          {/* Status bar */}
          <div className="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-stone-200 bg-stone-50/80 px-4 py-2.5 text-xs">
            <div className="flex flex-wrap items-center gap-2">
              <span className="inline-flex items-center gap-1.5 rounded-md bg-blue-600/10 px-2.5 py-0.5 font-semibold text-blue-700">
                <Wifi className="h-3 w-3" /> SSH connected
              </span>
              <span className="inline-flex items-center gap-1.5 rounded-md bg-emerald-600/10 px-2.5 py-0.5 font-semibold text-emerald-700">
                <Play className="h-3 w-3" /> running
              </span>
              <span className="rounded-md border border-stone-200 bg-white px-2.5 py-0.5 font-mono text-[11px] text-stone-600">
                {preset.runtime}
              </span>
            </div>
            <span className="inline-flex items-center gap-1 font-mono text-[11px] text-stone-500">
              <Lock className="h-3 w-3 text-blue-600" /> StrictHostKeyChecking
            </span>
          </div>

          {/* 3-col metrics */}
          <div className="grid gap-3 sm:grid-cols-3">
            <div className="rounded-xl border border-stone-200 bg-white p-3.5">
              <div className="flex items-center gap-2 text-xs font-medium text-stone-500">
                <Server className="h-3.5 w-3.5 text-blue-600" />
                Forwarded Port
              </div>
              <div className="mt-1.5 font-mono text-xs font-semibold text-[#111318]">
                {preset.port}
              </div>
            </div>
            <div className="rounded-xl border border-stone-200 bg-white p-3.5">
              <div className="flex items-center gap-2 text-xs font-medium text-stone-500">
                <FolderSync className="h-3.5 w-3.5 text-orange-600" />
                Sync Engine
              </div>
              <div className="mt-1.5 font-mono text-xs font-semibold text-[#111318]">
                {preset.syncMethod}
              </div>
            </div>
            <div className="rounded-xl border border-stone-200 bg-white p-3.5">
              <div className="flex items-center gap-2 text-xs font-medium text-stone-500">
                <Activity className="h-3.5 w-3.5 text-emerald-600" />
                Host Telemetry
              </div>
              <div className="mt-1.5 font-mono text-xs font-semibold text-[#111318]">
                CPU {preset.cpu} · {preset.mem}
              </div>
            </div>
          </div>

          {/* Embedded dark terminal */}
          <div className="rounded-xl border border-stone-800 bg-[#111318] p-4 font-mono text-xs">
            <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2 border-b border-stone-800 pb-2 text-stone-400">
              <span className="text-blue-400">$ {preset.cmd}</span>
              <span className="inline-flex items-center gap-1 text-[11px] text-emerald-400">
                <CheckCircle2 className="h-3.5 w-3.5" /> Excludes: {preset.excludes}
              </span>
            </div>
            <div className="space-y-1 text-stone-300">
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
