"use client";

import { ArrowUpRight, Menu, X } from "lucide-react";
import { useState } from "react";
import { AnyspaceLogo } from "./AnyspaceLogo";

const GITHUB_URL = "https://github.com/jatinvaira/anyspace";

export function Navbar() {
  const [open, setOpen] = useState(false);

  return (
    <header className="sticky top-0 z-50 border-b border-stone-200/90 bg-[#faf9f6]/85 backdrop-blur-md">
      <div className="mx-auto flex h-16 max-w-7xl items-center justify-between px-4 sm:px-6">
        <a href="#" className="flex items-center gap-2.5">
          <AnyspaceLogo className="h-8 w-8" />
          <span className="text-base font-bold tracking-tight text-[#111318]">
            Anyspace
          </span>
          <span className="hidden rounded-md border border-stone-300 bg-white px-2 py-0.5 font-mono text-[10px] font-medium text-stone-600 sm:inline-block">
            Public · OSS
          </span>
        </a>

        <nav className="hidden items-center gap-7 text-sm font-medium text-stone-600 md:flex">
          <a href="#features" className="transition hover:text-[#111318]">
            Capabilities
          </a>
          <a href="#architecture" className="transition hover:text-[#111318]">
            Architecture
          </a>
          <a href="#setup" className="transition hover:text-[#111318]">
            Setup Guide
          </a>
          <a href="#download" className="transition hover:text-[#111318]">
            Install
          </a>
        </nav>

        <div className="flex items-center gap-2 sm:gap-3">
          <a
            href={GITHUB_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="hidden items-center gap-1 rounded-lg border border-stone-300 bg-white px-3 py-1.5 text-xs font-semibold text-stone-700 transition hover:border-stone-400 hover:text-[#111318] sm:inline-flex"
          >
            GitHub <ArrowUpRight className="h-3.5 w-3.5" />
          </a>
          <a
            href="#setup"
            className="inline-flex items-center gap-1.5 rounded-lg bg-[#111318] px-3.5 py-1.5 text-xs font-semibold text-white transition hover:bg-blue-600 sm:px-4"
          >
            Get Started
          </a>
          <button
            type="button"
            onClick={() => setOpen((v) => !v)}
            className="inline-flex items-center justify-center rounded-lg border border-stone-300 bg-white p-1.5 text-stone-700 md:hidden"
            aria-label="Toggle navigation menu"
          >
            {open ? <X className="h-4 w-4" /> : <Menu className="h-4 w-4" />}
          </button>
        </div>
      </div>

      {open && (
        <div className="border-t border-stone-200 bg-[#faf9f6] px-4 py-3 md:hidden">
          <nav className="flex flex-col gap-2 text-sm font-medium text-stone-700">
            <a href="#features" onClick={() => setOpen(false)} className="rounded-md px-2 py-1.5 hover:bg-stone-100">
              Capabilities
            </a>
            <a href="#architecture" onClick={() => setOpen(false)} className="rounded-md px-2 py-1.5 hover:bg-stone-100">
              Architecture
            </a>
            <a href="#setup" onClick={() => setOpen(false)} className="rounded-md px-2 py-1.5 hover:bg-stone-100">
              Setup Guide
            </a>
            <a href="#download" onClick={() => setOpen(false)} className="rounded-md px-2 py-1.5 hover:bg-stone-100">
              Install
            </a>
            <a
              href={GITHUB_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-1 rounded-md px-2 py-1.5 text-blue-600 hover:bg-stone-100"
            >
              GitHub <ArrowUpRight className="h-3.5 w-3.5" />
            </a>
          </nav>
        </div>
      )}
    </header>
  );
}
