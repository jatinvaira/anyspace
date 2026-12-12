"use client";

import { ArrowUpRight } from "lucide-react";
import { AnyspaceLogo } from "./AnyspaceLogo";

export function Navbar() {
  return (
    <header className="sticky top-0 z-50 border-b border-stone-200/90 bg-[#faf9f6]/85 backdrop-blur-md">
      <div className="mx-auto flex h-16 max-w-7xl items-center justify-between px-6">
        <a href="#" className="flex items-center gap-2.5">
          <AnyspaceLogo className="h-8 w-8" />
          <span className="text-base font-bold tracking-tight text-[#111318]">
            Anyspace
          </span>
          <span className="hidden rounded-md border border-stone-300 bg-white px-2 py-0.5 font-mono text-[10px] font-medium text-stone-600 sm:inline-block">
            v0.1 · OSS
          </span>
        </a>

        <nav className="hidden items-center gap-8 text-sm font-medium text-stone-600 md:flex">
          <a href="#features" className="transition hover:text-[#111318]">
            Capabilities
          </a>
          <a href="#architecture" className="transition hover:text-[#111318]">
            Architecture
          </a>
          <a href="#security" className="transition hover:text-[#111318]">
            Security
          </a>
          <a href="#download" className="transition hover:text-[#111318]">
            Install
          </a>
        </nav>

        <div className="flex items-center gap-3">
          <a
            href="#architecture"
            className="hidden items-center gap-1 rounded-lg border border-stone-300 bg-white px-3 py-1.5 text-xs font-semibold text-stone-700 transition hover:border-stone-400 hover:text-[#111318] sm:inline-flex"
          >
            System Design <ArrowUpRight className="h-3.5 w-3.5" />
          </a>
          <a
            href="#download"
            className="inline-flex items-center gap-1.5 rounded-lg bg-[#111318] px-4 py-1.5 text-xs font-semibold text-white transition hover:bg-blue-600"
          >
            Get Anyspace
          </a>
        </div>
      </div>
    </header>
  );
}
