import { ArrowRight, ArrowUpRight } from "lucide-react";
import { ArchitectureSection } from "@/components/ArchitectureSection";
import { BentoFeatures } from "@/components/BentoFeatures";
import { DownloadSection } from "@/components/DownloadSection";
import { Footer } from "@/components/Footer";
import { Navbar } from "@/components/Navbar";
import { SetupGuide } from "@/components/SetupGuide";
import { SystemDiagrams } from "@/components/SystemDiagrams";
import { WorkspaceMockup } from "@/components/WorkspaceMockup";

const GITHUB_URL = "https://github.com/jatinvaira/anyspace";

export default function HomePage() {
  return (
    <div className="min-h-screen overflow-x-clip bg-[#faf9f6]">
      <Navbar />

      {/* Hero */}
      <section className="relative overflow-hidden bg-dot-matrix pb-20 pt-14 sm:pb-24 sm:pt-20">
        <div className="mx-auto max-w-7xl px-4 text-center sm:px-6">
          <a
            href={GITHUB_URL}
            target="_blank"
            rel="noopener noreferrer"
            className="mx-auto inline-flex items-center gap-2 rounded-full border border-stone-300 bg-white px-3.5 py-1 text-xs font-semibold text-stone-700 shadow-xs transition hover:border-blue-400 hover:text-blue-700"
          >
            <span className="h-2 w-2 rounded-full bg-blue-600" />
            Open Source on GitHub · Windows &amp; Linux · Any Project Type
            <ArrowUpRight className="h-3.5 w-3.5" />
          </a>

          <h1 className="mx-auto mt-7 max-w-4xl text-4xl font-extrabold tracking-[-0.03em] text-[#111318] sm:text-6xl sm:leading-[1.06]">
            Turn any Linux server into your{" "}
            <span className="text-blue-600">remote dev workspace.</span>
          </h1>

          <p className="mx-auto mt-6 max-w-2xl text-base leading-relaxed text-stone-600 sm:text-lg">
            Anyspace is a local-first workspace controller. Run Docker Compose,
            Node.js, Python, Rust, or Go projects on your own hardware from
            Windows or Linux—with verified OpenSSH tunnels, resilient file sync,
            and live host telemetry.
          </p>

          <div className="mt-9 flex flex-wrap items-center justify-center gap-3.5">
            <a
              href="#setup"
              className="inline-flex items-center gap-2 rounded-xl bg-[#111318] px-6 py-3 text-sm font-semibold text-white shadow-sm transition hover:bg-blue-600"
            >
              Quick Setup Guide
              <ArrowRight className="h-4 w-4" />
            </a>
            <a
              href={GITHUB_URL}
              target="_blank"
              rel="noopener noreferrer"
              className="inline-flex items-center gap-2 rounded-xl border border-stone-300 bg-white px-6 py-3 text-sm font-semibold text-[#111318] transition hover:border-stone-400 hover:bg-stone-50"
            >
              View on GitHub
              <ArrowUpRight className="h-4 w-4 text-blue-600" />
            </a>
          </div>

          {/* Supported stacks bar */}
          <div className="mt-10 flex flex-wrap items-center justify-center gap-x-3 gap-y-2 text-xs font-medium text-stone-500">
            <span>Auto-detects:</span>
            {["Docker Compose", "Node.js", "Python", "Rust", "Go", "Makefile", "Static"].map(
              (stack) => (
                <span
                  key={stack}
                  className="rounded-md border border-stone-200 bg-white px-2.5 py-0.5 font-mono text-[11px] text-stone-700"
                >
                  {stack}
                </span>
              ),
            )}
          </div>

          <WorkspaceMockup />
        </div>
      </section>

      <BentoFeatures />
      <ArchitectureSection />
      <SystemDiagrams />
      <SetupGuide />
      <DownloadSection />
      <Footer />
    </div>
  );
}
