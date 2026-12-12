import { Terminal } from "lucide-react";

export function Footer() {
  return (
    <footer className="border-t border-slate-800/80 bg-[#05070b] py-12">
      <div className="mx-auto flex max-w-7xl flex-col items-center justify-between gap-6 px-6 sm:flex-row">
        <div className="flex items-center gap-2.5 text-sm text-slate-400">
          <span className="flex h-7 w-7 items-center justify-center rounded-md border border-slate-800 bg-slate-900 text-emerald-400">
            <Terminal className="h-3.5 w-3.5" />
          </span>
          <span>
            <strong className="text-slate-200">Anyspace</strong> — Local-first
            remote workspace controller.
          </span>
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
        </div>
      </div>
    </footer>
  );
}
