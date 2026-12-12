import { ArrowUpRight } from "lucide-react";
import { AnyspaceLogo } from "./AnyspaceLogo";

export function Footer() {
  return (
    <footer className="border-t border-stone-200 bg-white py-12">
      <div className="mx-auto flex max-w-7xl flex-col items-center justify-between gap-6 px-6 sm:flex-row">
        <div className="flex flex-wrap items-center gap-2.5 text-sm text-stone-600">
          <AnyspaceLogo className="h-7 w-7" />
          <span>
            <strong className="text-[#111318]">Anyspace</strong> — Local-first
            remote workspace controller.
          </span>
          <span className="text-stone-300">·</span>
          <a
            href="https://folio.vaira.cc"
            target="_blank"
            rel="noopener noreferrer"
            className="inline-flex items-center gap-1 font-medium text-blue-600 transition hover:text-blue-700"
          >
            folio.vaira.cc
            <ArrowUpRight className="h-3.5 w-3.5" />
          </a>
        </div>
        <div className="flex items-center gap-6 text-xs font-medium text-stone-500">
          <a href="#features" className="hover:text-[#111318]">
            Capabilities
          </a>
          <a href="#architecture" className="hover:text-[#111318]">
            Architecture
          </a>
          <a href="#security" className="hover:text-[#111318]">
            Security
          </a>
          <a href="#download" className="hover:text-[#111318]">
            Install
          </a>
          <a
            href="https://folio.vaira.cc"
            target="_blank"
            rel="noopener noreferrer"
            className="text-stone-700 hover:text-blue-600"
          >
            Portfolio
          </a>
        </div>
      </div>
    </footer>
  );
}
