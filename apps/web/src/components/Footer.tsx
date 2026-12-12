import { ArrowUpRight } from "lucide-react";
import { AnyspaceLogo } from "./AnyspaceLogo";

const GITHUB_URL = "https://github.com/jatinvaira/anyspace";

export function Footer() {
  return (
    <footer className="border-t border-stone-200 bg-white py-14">
      <div className="mx-auto max-w-7xl px-6">
        <div className="grid gap-10 border-b border-stone-200 pb-10 sm:grid-cols-2 lg:grid-cols-4">
          <div className="sm:col-span-2">
            <div className="flex items-center gap-2.5">
              <AnyspaceLogo className="h-7 w-7" />
              <span className="text-base font-bold text-[#111318]">Anyspace</span>
            </div>
            <p className="mt-3 max-w-sm text-sm text-stone-600">
              Local-first, bring-your-own-server remote workspace controller for
              Windows and Linux over standard OpenSSH.
            </p>
            <div className="mt-4 flex flex-wrap items-center gap-4 text-xs font-semibold">
              <a
                href={GITHUB_URL}
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-1 text-[#111318] hover:text-blue-600"
              >
                github.com/jatinvaira/anyspace
                <ArrowUpRight className="h-3.5 w-3.5" />
              </a>
              <a
                href="https://folio.vaira.cc"
                target="_blank"
                rel="noopener noreferrer"
                className="inline-flex items-center gap-1 text-blue-600 hover:text-blue-700"
              >
                folio.vaira.cc
                <ArrowUpRight className="h-3.5 w-3.5" />
              </a>
            </div>
          </div>

          <div>
            <div className="mb-3 text-xs font-bold uppercase tracking-wider text-stone-400">
              Documentation
            </div>
            <ul className="space-y-2 text-sm text-stone-600">
              <li>
                <a
                  href={`${GITHUB_URL}/blob/main/README.md`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[#111318]"
                >
                  README &amp; Diagrams
                </a>
              </li>
              <li>
                <a
                  href={`${GITHUB_URL}/blob/main/docs/ARCHITECTURE.md`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[#111318]"
                >
                  Architecture Spec
                </a>
              </li>
              <li>
                <a
                  href={`${GITHUB_URL}/blob/main/docs/WORKSPACE-SPEC.md`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[#111318]"
                >
                  Workspace YAML Spec
                </a>
              </li>
              <li>
                <a
                  href={`${GITHUB_URL}/blob/main/docs/SECURITY.md`}
                  target="_blank"
                  rel="noopener noreferrer"
                  className="hover:text-[#111318]"
                >
                  Security &amp; Threat Model
                </a>
              </li>
            </ul>
          </div>

          <div>
            <div className="mb-3 text-xs font-bold uppercase tracking-wider text-stone-400">
              Product
            </div>
            <ul className="space-y-2 text-sm text-stone-600">
              <li>
                <a href="#features" className="hover:text-[#111318]">
                  Capabilities
                </a>
              </li>
              <li>
                <a href="#architecture" className="hover:text-[#111318]">
                  System Design
                </a>
              </li>
              <li>
                <a href="#setup" className="hover:text-[#111318]">
                  Setup Guide
                </a>
              </li>
              <li>
                <a href="#download" className="hover:text-[#111318]">
                  Install Scripts
                </a>
              </li>
            </ul>
          </div>
        </div>

        <div className="mt-8 flex flex-col items-center justify-between gap-4 text-xs text-stone-500 sm:flex-row">
          <span>Anyspace — Open Source Remote Workspace Controller</span>
          <a
            href="https://folio.vaira.cc"
            target="_blank"
            rel="noopener noreferrer"
            className="font-medium text-stone-600 hover:text-blue-600"
          >
            Built by Vaira · folio.vaira.cc
          </a>
        </div>
      </div>
    </footer>
  );
}
