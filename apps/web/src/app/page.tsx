import { ArrowRight, Shield, Sparkles } from "lucide-react";
import { ArchitectureSection } from "@/components/ArchitectureSection";
import { BentoFeatures } from "@/components/BentoFeatures";
import { DownloadSection } from "@/components/DownloadSection";
import { Footer } from "@/components/Footer";
import { Navbar } from "@/components/Navbar";
import { WorkspaceMockup } from "@/components/WorkspaceMockup";

export default function HomePage() {
  return (
    <div className="min-h-screen bg-[#06090e]">
      <Navbar />

      {/* Hero */}
      <section className="relative overflow-hidden bg-grid-pattern pb-24 pt-20">
        <div className="glow-emerald pointer-events-none absolute inset-0" />
        <div className="relative mx-auto max-w-7xl px-6 text-center">
          <div className="mx-auto inline-flex items-center gap-2 rounded-full border border-emerald-400/25 bg-emerald-400/10 px-3.5 py-1 text-xs font-medium text-emerald-300">
            <Sparkles className="h-3.5 w-3.5" />
            Windows &amp; Linux · Any Project Type · Zero Cloud Lock-In
          </div>

          <h1 className="mx-auto mt-6 max-w-4xl text-4xl font-extrabold tracking-tight text-white sm:text-6xl sm:leading-[1.08]">
            Turn any Linux server into your{" "}
            <span className="bg-gradient-to-r from-emerald-300 via-teal-200 to-sky-300 bg-clip-text text-transparent">
              remote dev workspace
            </span>
          </h1>

          <p className="mx-auto mt-6 max-w-2xl text-base leading-relaxed text-slate-400 sm:text-lg">
            Anyspace is a local-first workspace controller. Run Docker Compose,
            Node.js, Python, Rust, or Go projects on your own hardware from
            Windows or Linux—with verified OpenSSH tunnels, resilient file sync,
            and live host telemetry.
          </p>

          <div className="mt-9 flex flex-wrap items-center justify-center gap-4">
            <a
              href="#download"
              className="inline-flex items-center gap-2 rounded-xl bg-emerald-400 px-6 py-3 text-sm font-semibold text-slate-950 shadow-lg shadow-emerald-500/20 transition hover:bg-emerald-300"
            >
              Download for Windows &amp; Linux
              <ArrowRight className="h-4 w-4" />
            </a>
            <a
              href="#architecture"
              className="inline-flex items-center gap-2 rounded-xl border border-slate-700/80 bg-slate-900/70 px-6 py-3 text-sm font-semibold text-slate-200 transition hover:border-slate-600 hover:bg-slate-800"
            >
              <Shield className="h-4 w-4 text-emerald-400" />
              Explore Architecture
            </a>
          </div>

          {/* Supported stacks bar */}
          <div className="mt-10 flex flex-wrap items-center justify-center gap-x-6 gap-y-2 text-xs font-medium text-slate-500">
            <span>Supports:</span>
            {["Docker Compose", "Node.js", "Python", "Rust", "Go", "Makefile", "Static"].map(
              (stack) => (
                <span key={stack} className="text-slate-400">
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
      <DownloadSection />
      <Footer />
    </div>
  );
}
