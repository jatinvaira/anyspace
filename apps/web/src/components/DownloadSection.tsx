"use client";

import { ArrowUpRight, Box, Check, Copy, Monitor, Package, Server, Terminal } from "lucide-react";
import { useState } from "react";

const RELEASES_URL = "https://github.com/jatinvaira/anyspace/releases";

function CopyCommand({ cmd }: { cmd: string }) {
  const [copied, setCopied] = useState(false);

  const copy = () => {
    navigator.clipboard.writeText(cmd);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="mt-4 flex min-w-0 items-center justify-between gap-2 rounded-xl border border-stone-200 bg-stone-50 px-3.5 py-2.5 font-mono text-xs text-[#111318]">
      <span className="min-w-0 truncate">{cmd}</span>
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
          Install &amp; Packages
        </span>
        <h2 className="mt-3 text-3xl font-bold tracking-tight text-[#111318] sm:text-4xl">
          Install from your favorite package manager.
        </h2>
        <p className="mt-3 text-base text-stone-600">
          Published across npm, PyPI, crates.io, GitHub Container Registry, and
          native Windows/Linux desktop installers.
        </p>
      </div>

      {/* Package Managers */}
      <div className="mt-12 grid gap-5 md:grid-cols-2 lg:grid-cols-4">
        <div className="min-w-0 rounded-2xl border border-stone-200 bg-white p-5 shadow-xs">
          <div className="flex items-center justify-between">
            <span className="inline-flex items-center gap-2 text-sm font-bold text-[#111318]">
              <Package className="h-4 w-4 text-rose-600" /> npm
            </span>
            <a
              href="https://www.npmjs.com/package/@jatinvaira/anyspace"
              target="_blank"
              rel="noopener noreferrer"
              className="text-xs font-medium text-stone-400 hover:text-blue-600"
            >
              <ArrowUpRight className="h-4 w-4" />
            </a>
          </div>
          <p className="mt-2 text-xs text-stone-500">
            Cross-platform CLI wrapper for Windows &amp; Linux.
          </p>
          <CopyCommand cmd="npm i -g @jatinvaira/anyspace" />
        </div>

        <div className="min-w-0 rounded-2xl border border-stone-200 bg-white p-5 shadow-xs">
          <div className="flex items-center justify-between">
            <span className="inline-flex items-center gap-2 text-sm font-bold text-[#111318]">
              <Box className="h-4 w-4 text-blue-600" /> PyPI
            </span>
            <a
              href="https://pypi.org/project/anyspace-cli/"
              target="_blank"
              rel="noopener noreferrer"
              className="text-xs font-medium text-stone-400 hover:text-blue-600"
            >
              <ArrowUpRight className="h-4 w-4" />
            </a>
          </div>
          <p className="mt-2 text-xs text-stone-500">
            Install via pip, pipx, or uvx on Windows &amp; Linux.
          </p>
          <CopyCommand cmd="pip install anyspace-cli" />
        </div>

        <div className="min-w-0 rounded-2xl border border-stone-200 bg-white p-5 shadow-xs">
          <div className="flex items-center justify-between">
            <span className="inline-flex items-center gap-2 text-sm font-bold text-[#111318]">
              <Terminal className="h-4 w-4 text-orange-600" /> crates.io
            </span>
            <a
              href="https://crates.io/crates/anyspace-agent"
              target="_blank"
              rel="noopener noreferrer"
              className="text-xs font-medium text-stone-400 hover:text-blue-600"
            >
              <ArrowUpRight className="h-4 w-4" />
            </a>
          </div>
          <p className="mt-2 text-xs text-stone-500">
            Compile native Rust agent &amp; runner directly.
          </p>
          <CopyCommand cmd="cargo install anyspace-agent" />
        </div>

        <div className="min-w-0 rounded-2xl border border-stone-200 bg-white p-5 shadow-xs">
          <div className="flex items-center justify-between">
            <span className="inline-flex items-center gap-2 text-sm font-bold text-[#111318]">
              <Server className="h-4 w-4 text-emerald-600" /> GHCR Docker
            </span>
            <a
              href="https://github.com/jatinvaira/anyspace/pkgs/container/anyspace-runner"
              target="_blank"
              rel="noopener noreferrer"
              className="text-xs font-medium text-stone-400 hover:text-blue-600"
            >
              <ArrowUpRight className="h-4 w-4" />
            </a>
          </div>
          <p className="mt-2 text-xs text-stone-500">
            Prebuilt Linux runner container image.
          </p>
          <CopyCommand cmd="docker pull ghcr.io/jatinvaira/anyspace-runner:latest" />
        </div>
      </div>

      {/* Desktop Installers & Build Scripts */}
      <div className="mt-6 grid gap-6 lg:grid-cols-3">
        <div className="rounded-2xl border border-stone-200 bg-white p-6 shadow-xs">
          <div className="mb-4 flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-blue-600/10 text-blue-600">
                <Monitor className="h-5 w-5" />
              </div>
              <div>
                <h3 className="font-bold text-[#111318]">Windows 10 / 11</h3>
                <p className="text-xs text-stone-500">Tauri .msi / .exe Installer</p>
              </div>
            </div>
            <a
              href={RELEASES_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 font-mono text-xs font-semibold text-blue-600 hover:underline"
            >
              Releases <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </div>
          <p className="text-sm text-stone-600">
            Download the prebuilt <code className="font-mono">.msi</code> /{" "}
            <code className="font-mono">.exe</code> from GitHub Releases or build locally:
          </p>
          <CopyCommand cmd=".\scripts\package-windows-desktop.ps1" />
        </div>

        <div className="rounded-2xl border border-stone-200 bg-white p-6 shadow-xs">
          <div className="mb-4 flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-stone-900 text-white">
                <Terminal className="h-5 w-5" />
              </div>
              <div>
                <h3 className="font-bold text-[#111318]">Linux Desktop</h3>
                <p className="text-xs text-stone-500">.deb &amp; .AppImage Bundles</p>
              </div>
            </div>
            <a
              href={RELEASES_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 font-mono text-xs font-semibold text-blue-600 hover:underline"
            >
              Releases <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </div>
          <p className="text-sm text-stone-600">
            Download the <code className="font-mono">.deb</code> or{" "}
            <code className="font-mono">.AppImage</code> from GitHub Releases or package locally:
          </p>
          <CopyCommand cmd="./scripts/package-linux-desktop.sh" />
        </div>

        <div className="rounded-2xl border border-orange-200 bg-white p-6 shadow-xs">
          <div className="mb-4 flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="flex h-10 w-10 items-center justify-center rounded-xl bg-orange-500/10 text-orange-600">
                <Server className="h-5 w-5" />
              </div>
              <div>
                <h3 className="font-bold text-[#111318]">Remote Linux Host</h3>
                <p className="text-xs text-stone-500">Allowlisted runner binary</p>
              </div>
            </div>
            <a
              href={RELEASES_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 font-mono text-xs font-semibold text-blue-600 hover:underline"
            >
              Binary <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </div>
          <p className="text-sm text-stone-600">
            Install <code className="font-mono text-[#111318]">anyspace-runner</code> on
            your Linux server via Cargo or the release binary:
          </p>
          <CopyCommand cmd="cargo install anyspace-runner" />
        </div>
      </div>
    </section>
  );
}
