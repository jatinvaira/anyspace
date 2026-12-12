"use client";

import { ArrowRight, ArrowLeftRight, Lock, RefreshCw, Server, ShieldAlert, Terminal } from "lucide-react";
import { useState } from "react";

type DiagramTab = "architecture" | "recovery" | "security";

export function SystemDiagrams() {
  const [tab, setTab] = useState<DiagramTab>("architecture");

  return (
    <section className="mx-auto max-w-7xl px-6 py-24">
      <div className="mb-10 flex flex-col justify-between gap-6 border-b border-stone-200 pb-6 md:flex-row md:items-end">
        <div>
          <span className="font-mono text-xs font-semibold uppercase tracking-widest text-blue-600">
            Visual System Design
          </span>
          <h2 className="mt-2 text-3xl font-bold tracking-tight text-[#111318] sm:text-4xl">
            How every packet, process, and key flows.
          </h2>
        </div>

        <div className="flex flex-wrap rounded-xl border border-stone-200 bg-white p-1 shadow-xs">
          {[
            { id: "architecture", label: "System Topology" },
            { id: "recovery", label: "Tunnel & Sync Recovery" },
            { id: "security", label: "Security Boundaries" },
          ].map((t) => (
            <button
              key={t.id}
              type="button"
              onClick={() => setTab(t.id as DiagramTab)}
              className={`rounded-lg px-3.5 py-1.5 text-xs font-semibold transition ${
                tab === t.id
                  ? "bg-[#111318] text-white"
                  : "text-stone-600 hover:text-[#111318]"
              }`}
            >
              {t.label}
            </button>
          ))}
        </div>
      </div>

      {tab === "architecture" && (
        <div className="rounded-2xl border border-stone-200 bg-white p-6 sm:p-10 shadow-xs">
          <div className="grid items-stretch gap-6 lg:grid-cols-[1fr_auto_1fr]">
            {/* Client Box */}
            <div className="min-w-0 rounded-xl border border-stone-200 bg-stone-50/70 p-4 sm:p-6">
              <div className="mb-4 flex items-center justify-between">
                <span className="font-mono text-xs font-bold uppercase tracking-wider text-blue-600">
                  Workstation (Windows / Linux)
                </span>
                <Terminal className="h-4 w-4 text-stone-400" />
              </div>
              <div className="space-y-3">
                <div className="rounded-lg border border-stone-200 bg-white p-3.5">
                  <div className="text-xs font-bold text-[#111318]">
                    Desktop App (Tauri 2 + React)
                  </div>
                  <div className="mt-1 font-mono text-[11px] text-stone-500">
                    HTTP + SSE (/events) → 127.0.0.1:9477
                  </div>
                </div>
                <div className="rounded-lg border border-blue-200 bg-blue-50/50 p-3.5">
                  <div className="text-xs font-bold text-[#111318]">
                    anyspace-agent (Rust Control Plane)
                  </div>
                  <div className="mt-1 font-mono text-[11px] text-stone-600">
                    Dispatcher · Reconcile · Project Detect · Catalog Vault
                  </div>
                </div>
                <div className="rounded-lg border border-stone-200 bg-white p-3.5">
                  <div className="text-xs font-bold text-[#111318]">
                    ~/.anyspace (%USERPROFILE%\.anyspace)
                  </div>
                  <div className="mt-1 font-mono text-[11px] text-stone-500">
                    workspaces/*.yaml · known_hosts · secrets/ (0600)
                  </div>
                </div>
              </div>
            </div>

            {/* Transport Arrow */}
            <div className="flex flex-col items-center justify-center gap-2 py-2">
              <div className="rounded-full border border-stone-300 bg-white px-3 py-1 font-mono text-[11px] font-semibold text-[#111318] shadow-xs">
                OpenSSH
              </div>
              <ArrowLeftRight className="h-5 w-5 text-blue-600 rotate-90 lg:rotate-0" />
              <div className="text-center font-mono text-[11px] text-stone-500">
                <div>-L Port Tunnels</div>
                <div>rsync / tar-over-ssh</div>
                <div>Framed JSON stdio</div>
              </div>
            </div>

            {/* Remote Box */}
            <div className="min-w-0 rounded-xl border border-stone-800 bg-[#111318] p-4 text-stone-100 sm:p-6">
              <div className="mb-4 flex items-center justify-between">
                <span className="font-mono text-xs font-bold uppercase tracking-wider text-orange-400">
                  Remote Linux Host (Ubuntu / Debian)
                </span>
                <Server className="h-4 w-4 text-stone-400" />
              </div>
              <div className="space-y-3">
                <div className="rounded-lg border border-stone-700 bg-stone-900/90 p-3.5">
                  <div className="text-xs font-bold text-white">
                    sshd (Port 22) → anyspace-runner
                  </div>
                  <div className="mt-1 font-mono text-[11px] text-stone-400">
                    Allowlisted binary · Zero open daemon ports
                  </div>
                </div>
                <div className="grid gap-3 sm:grid-cols-2">
                  <div className="rounded-lg border border-stone-700 bg-stone-900/60 p-3">
                    <div className="text-xs font-bold text-blue-400">
                      Compose Runtime
                    </div>
                    <div className="mt-1 font-mono text-[11px] text-stone-400">
                      docker compose up/stop/ps/logs
                    </div>
                  </div>
                  <div className="rounded-lg border border-stone-700 bg-stone-900/60 p-3">
                    <div className="text-xs font-bold text-emerald-400">
                      Process Runtime
                    </div>
                    <div className="mt-1 font-mono text-[11px] text-stone-400">
                      .anyspace.pid + .anyspace.log
                    </div>
                  </div>
                </div>
                <div className="rounded-lg border border-stone-700 bg-stone-900/60 p-3.5">
                  <div className="text-xs font-bold text-white">
                    Host Telemetry &amp; Port Probes
                  </div>
                  <div className="mt-1 font-mono text-[11px] text-stone-400">
                    CPU · Memory · Disk · Network · TCP health checks
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      )}

      {tab === "recovery" && (
        <div className="rounded-2xl border border-stone-200 bg-white p-6 sm:p-10 shadow-xs">
          <div className="grid gap-4 md:grid-cols-4">
            {[
              {
                step: "01",
                title: "Network Drop Detected",
                desc: "Session probe or SSH tunnel exits unexpectedly. Agent emits SSE offline/reconnecting event.",
                icon: RefreshCw,
              },
              {
                step: "02",
                title: "Jittered Backoff",
                desc: "Reconnect loop retries SSH handshake with exponential + jittered backoff without blocking UI.",
                icon: ArrowRight,
              },
              {
                step: "03",
                title: "Tunnels & State Reconciled",
                desc: "All tracked -L port forwards are re-bound; runner queries compose ps or .anyspace.pid.",
                icon: Server,
              },
              {
                step: "04",
                title: "Resumable Sync",
                desc: "Interrupted rsync (--partial) or tar-over-ssh transfers resume cleanly without remote deletes.",
                icon: Terminal,
              },
            ].map((item) => {
              const Icon = item.icon;
              return (
                <div
                  key={item.step}
                  className="rounded-xl border border-stone-200 bg-stone-50/70 p-5"
                >
                  <div className="mb-3 flex items-center justify-between">
                    <span className="font-mono text-xs font-bold text-blue-600">
                      STEP {item.step}
                    </span>
                    <Icon className="h-4 w-4 text-stone-400" />
                  </div>
                  <h3 className="text-sm font-bold text-[#111318]">{item.title}</h3>
                  <p className="mt-1.5 text-xs leading-relaxed text-stone-600">
                    {item.desc}
                  </p>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {tab === "security" && (
        <div className="rounded-2xl border border-stone-200 bg-white p-6 sm:p-10 shadow-xs">
          <div className="grid gap-6 md:grid-cols-3">
            <div className="rounded-xl border border-stone-200 bg-stone-50/70 p-5">
              <Lock className="mb-3 h-5 w-5 text-blue-600" />
              <h3 className="text-sm font-bold text-[#111318]">
                Loopback-Only Agent
              </h3>
              <p className="mt-1.5 text-xs leading-relaxed text-stone-600">
                anyspace-agent binds exclusively to 127.0.0.1:9477. No external
                LAN or public listener is opened on the workstation.
              </p>
            </div>
            <div className="rounded-xl border border-orange-200 bg-orange-50/40 p-5">
              <ShieldAlert className="mb-3 h-5 w-5 text-orange-600" />
              <h3 className="text-sm font-bold text-[#111318]">
                Strict Host-Key Enforcement
              </h3>
              <p className="mt-1.5 text-xs leading-relaxed text-stone-600">
                Uses an isolated ~/.anyspace/known_hosts file with
                StrictHostKeyChecking=yes. Key mismatches immediately block with{" "}
                <code className="font-mono">host_key_changed</code>.
              </p>
            </div>
            <div className="rounded-xl border border-stone-200 bg-stone-50/70 p-5">
              <Server className="mb-3 h-5 w-5 text-emerald-600" />
              <h3 className="text-sm font-bold text-[#111318]">
                Allowlisted Runner &amp; Excludes
              </h3>
              <p className="mt-1.5 text-xs leading-relaxed text-stone-600">
                anyspace-runner rejects arbitrary shell operations (only allowlisted
                protocol ops). .git and .env are forcibly excluded from sync.
              </p>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
