"use client";

import { Check, Copy, Monitor, Server, Terminal } from "lucide-react";
import { useState } from "react";

function CopyCommand({ cmd }: { cmd: string }) {
  const [copied, setCopied] = useState(false);

  const copy = () => {
    navigator.clipboard.writeText(cmd);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="mt-4 flex items-center justify-between gap-2 rounded-xl border border-slate-800 bg-[#06090e] px-3.5 py-2.5 font-mono text-xs text-slate-300">
      <span className="truncate">{cmd}</span>
      <button
        type="button"
        onClick={copy}
        className="shrink-0 rounded-md p-1 text-slate-400 transition hover:bg-slate-800 hover:text-white"
        aria-label="Copy command"
      >
        {copied ? (
          <Check className="h-3.5 w-3.5 text-emerald-400" />
        ) : (
          <Copy className="h-3.5 w-3.5" />
        )}
      </button>
    </div>
  );
}

export function DownloadSection() {
  return (
    <section id="download" className="mx-auto max-w-7xl px-6 py-24">
      <div className="mx-auto max-w-2xl text-center">
        <span className="text-xs font-semibold uppercase tracking-widest text-emerald-400">
          Get Started
        </span>
        <h2 className="mt-3 text-3xl font-bold tracking-tight text-white sm:text-4xl">
          Run on Windows or Linux in minutes.
        </h2>
        <p className="mt-3 text-base text-slate-400">
          Build the desktop client on your workstation and install the lightweight
          runner on any Linux server you own.
        </p>
      </div>

      <div className="mt-14 grid gap-6 lg:grid-cols-3">
        <div className="rounded-2xl border border-slate-800 bg-[#0b1018] p-6">
          <div className="mb-4 flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-sky-400/10 text-sky-400">
              <Monitor className="h-5 w-5" />
            </div>
            <div>
              <h3 className="font-semibold text-white">Windows 10 / 11</h3>
              <p className="text-xs text-slate-400">Tauri MSI / NSIS + OpenSSH</p>
            </div>
          </div>
          <p className="text-sm text-slate-400">
            Packages the Rust sidecar agent and Tauri desktop bundle using PowerShell.
          </p>
          <CopyCommand cmd=".\scripts\package-windows-desktop.ps1" />
        </div>

        <div className="rounded-2xl border border-slate-800 bg-[#0b1018] p-6">
          <div className="mb-4 flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-emerald-400/10 text-emerald-400">
              <Terminal className="h-5 w-5" />
            </div>
            <div>
              <h3 className="font-semibold text-white">Linux Desktop</h3>
              <p className="text-xs text-slate-400">Ubuntu / Debian / Fedora</p>
            </div>
          </div>
          <p className="text-sm text-slate-400">
            Builds release binaries, verifies SHA256SUMS, and packages the desktop app.
          </p>
          <CopyCommand cmd="./scripts/package-linux-desktop.sh" />
        </div>

        <div className="rounded-2xl border border-emerald-500/30 bg-[#0b1018] p-6">
          <div className="mb-4 flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-amber-400/10 text-amber-400">
              <Server className="h-5 w-5" />
            </div>
            <div>
              <h3 className="font-semibold text-white">Remote Linux Host</h3>
              <p className="text-xs text-slate-400">Allowlisted runner binary</p>
            </div>
          </div>
          <p className="text-sm text-slate-400">
            Installs <code className="text-slate-200">anyspace-runner</code> on your
            Ubuntu/Linux server over SSH.
          </p>
          <CopyCommand cmd="./scripts/install-runner.sh target/release/anyspace-runner" />
        </div>
      </div>
    </section>
  );
}
