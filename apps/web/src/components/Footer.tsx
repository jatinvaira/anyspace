import { ArrowUpRight } from "lucide-react";
import { AnyspaceLogo } from "./AnyspaceLogo";

export function Footer() {
  return (
    <footer className="border-t border-slate-800/80 bg-[#05070b] py-12">
      <div className="mx-auto flex max-w-7xl flex-col items-center justify-between gap-6 px-6 sm:flex-row">
        <div className="flex flex-wrap items-center gap-2.5 text-sm text-slate-400">
          <AnyspaceLogo className="h-7 w-7" />
          <span>
            <strong className="text-slate-200">Anyspace</strong> — Local-first
            remote workspace controller.
          </span>
          <span className="text-slate-700">·</span>
          <a
            href="https://folio.vaira.cc"
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex items-center gap-1 text-emerald-400 transition hover:text-emerald-300"
          >
            folio.vaira.cc
            <ArrowUpRight className="h-3.5 w-3.5" />
          </a>
        </div>
        <div className="flex items-center gap-6 text-xs text-slate-500">
          <a href="#features" className="hover:text-slate-300">
            Features
          </a>
          <a href="#architecture" className="hover:text-slate-300">
            Architecture
          </a>
          <a href="#security" className="hover:text-slate-300">
            Security
          </a>
          <a href="#download" className="hover:text-slate-300">
            Download
          </a>
          <a
            href="https://folio.vaira.cc"
            target="_blank"
            rel="noopener noreferrer"
            className="text-slate-400 hover:text-emerald-300"
          >
            Portfolio
          </a>
        </div>
      </div>
    </footer>
  );
}
