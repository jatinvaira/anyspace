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
    <div className="mt-4 flex items-center justify-between gap-2 rounded-xl border border-stone-200 bg-stone-50 px-3.5 py-2.5 font-mono text-xs text-[#111318]">
      <span className="truncate">{cmd}</span>
      <button
        type="button"
        onClick={copy}
        className="shrink-0 rounded-md p-1 text-stone-500 transition hover:bg-stone-200 hover:text-[#111318]"
        aria-label="Copy command"
      >
        {copied ? (
          <Check className="h-3.5 w-3.5 text-emerald-600" />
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
        <span className="font-mono text-xs font-semibold uppercase tracking-widest text-blue-600">
          Get Started
        </span>
        <h2 className="mt-3 text-3xl font-bold tracking-tight text-[#111318] sm:text-4xl">
          Run on Windows or Linux in minutes.
        </h2>
        <p className="mt-3 text-base text-stone-600">
          Build the desktop client on your workstation and install the lightweight
          runner on any Linux server you own.
        </p>
      </div>

      <div className="mt-14 grid gap-6 lg:grid-cols-3">
        <div className="rounded-2xl border border-stone-200 bg-white p-6 shadow-xs">
          <div className="mb-4 flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-blue-600/10 text-blue-600">
              <Monitor className="h-5 w-5" />
            </div>
            <div>
              <h3 className="font-bold text-[#111318]">Windows 10 / 11</h3>
              <p className="text-xs text-stone-500">Tauri MSI / NSIS + OpenSSH</p>
            </div>
          </div>
          <p className="text-sm text-stone-600">
            Packages the Rust sidecar agent and Tauri desktop bundle using PowerShell.
          </p>
          <CopyCommand cmd=".\scripts\package-windows-desktop.ps1" />
        </div>

        <div className="rounded-2xl border border-stone-200 bg-white p-6 shadow-xs">
          <div className="mb-4 flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-stone-900 text-white">
              <Terminal className="h-5 w-5" />
            </div>
            <div>
              <h3 className="font-bold text-[#111318]">Linux Desktop</h3>
              <p className="text-xs text-stone-500">Ubuntu / Debian / Fedora</p>
            </div>
          </div>
          <p className="text-sm text-stone-600">
            Builds release binaries, verifies SHA256SUMS, and packages the desktop app.
          </p>
          <CopyCommand cmd="./scripts/package-linux-desktop.sh" />
        </div>

        <div className="rounded-2xl border border-orange-200 bg-white p-6 shadow-xs">
          <div className="mb-4 flex items-center gap-3">
            <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-orange-500/10 text-orange-600">
              <Server className="h-5 w-5" />
            </div>
            <div>
              <h3 className="font-bold text-[#111318]">Remote Linux Host</h3>
              <p className="text-xs text-stone-500">Allowlisted runner binary</p>
            </div>
          </div>
          <p className="text-sm text-stone-600">
            Installs <code className="font-mono text-[#111318]">anyspace-runner</code> on
            your Ubuntu/Linux server over SSH.
          </p>
          <CopyCommand cmd="./scripts/install-runner.sh target/release/anyspace-runner" />
        </div>
      </div>
    </section>
  );
}
