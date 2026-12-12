"use client";

import { ArrowRight, Check, Lock, Server, Terminal } from "lucide-react";
import { useState } from "react";

const TABS = [
  {
    id: "workspace",
    label: "workspace.yaml",
    code: `version: 1
name: acme-fullstack
source:
  kind: local
  path: C:\\Users\\dev\\projects\\acme-fullstack
connection:
  kind: ssh
  host: 203.0.113.42
  user: ubuntu
  port: 22
  identityFile: ~/.ssh/id_ed25519
runtime:
  kind: auto
  template: node
  startCmd: npm install && npm run dev -- --host 0.0.0.0
  memory: 4g
  cpus: 2
ports:
  - local: 5173
    remote: 5173
sync:
  mode: live-push
  delete: false
  exclude: [.git, .env, node_modules, dist]`,
  },
  {
    id: "protocol",
    label: "Runner Protocol (v1)",
    code: `// Length-prefixed JSON frame over SSH stdin/stdout
{
  "version": 1,
  "request_id": "req-91a4",
  "operation": "workspace.start",
  "input": {
    "name": "acme-fullstack",
    "idempotency_key": "k-1734031200",
    "runtime": {
      "kind": "process",
      "startCmd": "npm run dev -- --host 0.0.0.0"
    }
  },
  "timeout_ms": 15000
}`,
  },
  {
    id: "api",
    label: "Local Agent HTTP/SSE",
    code: `GET  http://127.0.0.1:9477/health
GET  http://127.0.0.1:9477/events          # SSE live stream
POST http://127.0.0.1:9477/projects/detect # Auto-detect stack
POST http://127.0.0.1:9477/workspaces      # Create workspace
GET  http://127.0.0.1:9477/workspaces/:name/diagnose
POST http://127.0.0.1:9477/dispatch        # ssh/sync/runtime ops`,
  },
];

export function ArchitectureSection() {
  const [tab, setTab] = useState("workspace");
  const current = TABS.find((t) => t.id === tab) ?? TABS[0];

  return (
    <section
      id="architecture"
      className="border-y border-slate-800/70 bg-[#080c12] py-24"
    >
      <div className="mx-auto max-w-7xl px-6">
        <div className="grid gap-12 lg:grid-cols-2 lg:items-center">
          <div>
            <span className="text-xs font-semibold uppercase tracking-widest text-emerald-400">
              System Design
            </span>
            <h2 className="mt-3 text-3xl font-bold tracking-tight text-white sm:text-4xl">
              Three clean boundaries. Zero magic.
            </h2>
            <p className="mt-4 text-base text-slate-400">
              Anyspace splits the interactive UI, the local Rust control plane, and
              the remote allowlisted runner so every failure mode is isolated and
              recoverable.
            </p>

            <div className="mt-8 space-y-5">
              {[
                {
                  icon: Terminal,
                  title: "1. Desktop UI (Tauri 2 + React)",
                  text: "Talks only to 127.0.0.1:9477 over HTTP & SSE. Never holds raw SSH keys or touches remote sockets directly.",
                },
                {
                  icon: Lock,
                  title: "2. Local Agent (anyspace-agent)",
                  text: "Manages ~/.anyspace state, host-key verification, SSH port forwards, sync transfers, and desired/observed reconciliation.",
                },
                {
                  icon: Server,
                  title: "3. Remote Runner (anyspace-runner)",
                  text: "Single static Linux binary executed over SSH stdio. Runs Docker Compose or tracked background processes with bounded logs.",
                },
              ].map((step) => {
                const Icon = step.icon;
                return (
                  <div key={step.title} className="flex gap-4">
                    <div className="mt-0.5 flex h-9 w-9 shrink-0 items-center justify-center rounded-lg border border-slate-800 bg-slate-900 text-emerald-400">
                      <Icon className="h-4 w-4" />
                    </div>
                    <div>
                      <h3 className="text-sm font-semibold text-white">
                        {step.title}
                      </h3>
                      <p className="mt-1 text-sm text-slate-400">{step.text}</p>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>

          <div className="overflow-hidden rounded-2xl border border-slate-800 bg-[#0b1018] shadow-2xl">
            <div className="flex items-center justify-between border-b border-slate-800 bg-[#0e141f] px-4 py-2.5">
              <div className="flex gap-1.5">
                {TABS.map((t) => (
                  <button
                    key={t.id}
                    type="button"
                    onClick={() => setTab(t.id)}
                    className={`rounded-md px-3 py-1 font-mono text-xs transition ${
                      tab === t.id
                        ? "bg-emerald-400/15 text-emerald-300"
                        : "text-slate-400 hover:text-slate-200"
                    }`}
                  >
                    {t.label}
                  </button>
                ))}
              </div>
            </div>
            <pre className="overflow-x-auto p-5 font-mono text-xs leading-relaxed text-slate-300">
              <code>{current.code}</code>
            </pre>
          </div>
        </div>

        {/* Security callout strip */}
        <div
          id="security"
          className="mt-16 grid gap-4 rounded-2xl border border-emerald-500/20 bg-emerald-950/10 p-6 sm:grid-cols-3"
        >
          {[
            "StrictHostKeyChecking=yes with isolated known_hosts",
            "Host-key change immediately blocks with host_key_changed",
            "No cloud control plane required to connect or run",
          ].map((item) => (
            <div key={item} className="flex items-start gap-2.5 text-sm text-slate-200">
              <Check className="mt-0.5 h-4 w-4 shrink-0 text-emerald-400" />
              <span>{item}</span>
            </div>
          ))}
        </div>
      </div>
    </section>
  );
}
