"use client";

import { ArrowUpRight, Check, Copy } from "lucide-react";
import { useState } from "react";

const GITHUB_URL = "https://github.com/jatinvaira/anyspace";

function CopyBlock({ code }: { code: string }) {
  const [copied, setCopied] = useState(false);

  const copy = () => {
    navigator.clipboard.writeText(code);
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  return (
    <div className="relative mt-3 rounded-xl border border-stone-800 bg-[#111318] p-4 font-mono text-xs text-stone-200">
      <button
        type="button"
        onClick={copy}
        className="absolute right-3 top-3 rounded-md border border-stone-700 bg-stone-900 p-1.5 text-stone-400 transition hover:text-white"
        aria-label="Copy snippet"
      >
        {copied ? (
          <Check className="h-3.5 w-3.5 text-emerald-400" />
        ) : (
          <Copy className="h-3.5 w-3.5" />
        )}
      </button>
      <pre className="overflow-x-auto pr-8 leading-relaxed">
        <code>{code}</code>
      </pre>
    </div>
  );
}

export function SetupGuide() {
  const [os, setOs] = useState<"windows" | "linux">("windows");

  return (
    <section
      id="setup"
      className="border-t border-stone-200 bg-white py-24"
    >
      <div className="mx-auto max-w-5xl px-6">
        <div className="mb-10 flex flex-col justify-between gap-6 md:flex-row md:items-end">
          <div>
            <span className="font-mono text-xs font-semibold uppercase tracking-widest text-blue-600">
              Setup Guide
            </span>
            <h2 className="mt-2 text-3xl font-bold tracking-tight text-[#111318] sm:text-4xl">
              From clone to running workspace in 3 steps.
            </h2>
          </div>

          <div className="inline-flex rounded-xl border border-stone-200 bg-stone-50 p-1">
            <button
              type="button"
              onClick={() => setOs("windows")}
              className={`rounded-lg px-4 py-1.5 text-xs font-semibold transition ${
                os === "windows"
                  ? "bg-[#111318] text-white"
                  : "text-stone-600 hover:text-[#111318]"
              }`}
            >
              Windows 10 / 11
            </button>
            <button
              type="button"
              onClick={() => setOs("linux")}
              className={`rounded-lg px-4 py-1.5 text-xs font-semibold transition ${
                os === "linux"
                  ? "bg-[#111318] text-white"
                  : "text-stone-600 hover:text-[#111318]"
              }`}
            >
              Linux
            </button>
          </div>
        </div>

        <div className="space-y-8">
          {/* Step 1 */}
          <div className="min-w-0 rounded-2xl border border-stone-200 bg-[#faf9f6] p-5 sm:p-6">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-base font-bold text-[#111318]">
                1. Clone the repository &amp; start the local agent
              </h3>
              <a
                href={GITHUB_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-1 font-mono text-xs font-medium text-blue-600 hover:underline"
              >
                jatinvaira/anyspace <ArrowUpRight className="h-3.5 w-3.5" />
              </a>
            </div>
            <p className="mt-1.5 text-sm text-stone-600">
              Install the local agent via npm, PyPI, or Cargo—or clone and run from source.
            </p>
            <CopyBlock
              code={
                os === "windows"
                  ? `# Option A: Install via npm, pip, or cargo
npm install -g @jatinvaira/anyspace
# or: pip install anyspace-cli
# or: cargo install anyspace-agent
anyspace`
                  : `# Option A: Install via npm, pip, or cargo
npm install -g @jatinvaira/anyspace
# or: pip install anyspace-cli
# or: cargo install anyspace-agent
anyspace`
              }
            />
          </div>

          {/* Step 2 */}
          <div className="min-w-0 rounded-2xl border border-stone-200 bg-[#faf9f6] p-5 sm:p-6">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-base font-bold text-[#111318]">
                2. Install <code className="font-mono">anyspace-runner</code> on your
                remote Linux host
              </h3>
              <a
                href={`${GITHUB_URL}/blob/main/scripts/install-runner.sh`}
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-1 font-mono text-xs font-medium text-blue-600 hover:underline"
              >
                install-runner.sh <ArrowUpRight className="h-3.5 w-3.5" />
              </a>
            </div>
            <p className="mt-1.5 text-sm text-stone-600">
              Build the release runner on Linux (or cross-compile) and copy it to{" "}
              <code className="font-mono">/usr/local/bin/anyspace-runner</code> on
              your server.
            </p>
            <CopyBlock
              code={`cargo build --release -p anyspace-runner
./scripts/install-runner.sh target/release/anyspace-runner`}
            />
          </div>

          {/* Step 3 */}
          <div className="min-w-0 rounded-2xl border border-stone-200 bg-[#faf9f6] p-5 sm:p-6">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h3 className="text-base font-bold text-[#111318]">
                3. Launch the Desktop App &amp; Auto-Detect your project
              </h3>
              <a
                href={`${GITHUB_URL}/blob/main/docs/INSTALL.md`}
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-1 font-mono text-xs font-medium text-blue-600 hover:underline"
              >
                docs/INSTALL.md <ArrowUpRight className="h-3.5 w-3.5" />
              </a>
            </div>
            <p className="mt-1.5 text-sm text-stone-600">
              {os === "windows"
                ? "Run the desktop dev client or build the Windows MSI/NSIS installer. Click + New Workspace and Auto-Detect any local folder."
                : "Run the desktop dev client or build the Linux bundle. Click + New Workspace and Auto-Detect any local folder."}
            </p>
            <CopyBlock
              code={
                os === "windows"
                  ? `cd apps\\desktop
npm install
npm run tauri dev
# Or package release installer:
..\\..\\scripts\\package-windows-desktop.ps1`
                  : `cd apps/desktop
npm install
npm run tauri dev
# Or package release bundle:
../../scripts/package-linux-desktop.sh`
              }
            />
          </div>
        </div>
      </div>
    </section>
  );
}
