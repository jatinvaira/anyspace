"use client";

import { ArrowUpRight, Terminal } from "lucide-react";

export function Navbar() {
  return (
    <header className="sticky top-0 z-50 border-b border-slate-800/70 bg-[#06090e]/80 backdrop-blur-xl">
      <div className="mx-auto flex h-16 max-w-7xl items-center justify-between px-6">
        <a href="#" className="flex items-center gap-2.5">
          <span className="flex h-8 w-8 items-center justify-center rounded-lg border border-emerald-400/30 bg-emerald-400/10 text-emerald-300">
            <Terminal className="h-4 w-4" />
          </span>
          <span className="text-base font-semibold tracking-tight text-white">
            Anyspace
          </span>
          <span className="hidden rounded-full border border-slate-700/80 bg-slate-900 px-2 py-0.5 text-[10px] font-medium text-slate-400 sm:inline-block">
            Open Source
          </span>
        </a>

        <nav className="hidden items-center gap-8 text-sm text-slate-400 md:flex">
          <a href="#features" className="transition hover:text-white">
            Features
          </a>
          <a href="#architecture" className="transition hover:text-white">
            Architecture
          </a>
          <a href="#security" className="transition hover:text-white">
            Security
          </a>
          <a href="#download" className="transition hover:text-white">
            Download
          </a>
        </nav>

        <div className="flex items-center gap-3">
          <a
            href="#architecture"
            className="hidden items-center gap-1 rounded-lg border border-slate-800 bg-slate-900/70 px-3 py-1.5 text-xs font-medium text-slate-300 transition hover:border-slate-700 hover:text-white sm:inline-flex"
          >
            Docs <ArrowUpRight className="h-3.5 w-3.5" />
          </a>
          <a
            href="#download"
            className="inline-flex items-center gap-1.5 rounded-lg bg-emerald-400 px-3.5 py-1.5 text-xs font-semibold text-slate-950 transition hover:bg-emerald-300"
          >
            Get Anyspace
          </a>
        </div>
      </div>
    </header>
  );
}
