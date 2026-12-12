import type { Metadata } from "next";
import { JetBrains_Mono, Plus_Jakarta_Sans } from "next/font/google";
import "./globals.css";

const sans = Plus_Jakarta_Sans({
  subsets: ["latin"],
  variable: "--font-sans",
  display: "swap",
});

const mono = JetBrains_Mono({
  subsets: ["latin"],
  variable: "--font-mono",
  display: "swap",
});

export const metadata: Metadata = {
  title: "Anyspace — Local-First Remote Workspace Controller",
  description:
    "Bring your own Linux server. Run Docker Compose, Node.js, Python, Rust, and Go projects from Windows or Linux over standard OpenSSH.",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en" className={`${sans.variable} ${mono.variable} dark`}>
      <body className="min-h-screen bg-[#06090e] font-sans text-slate-100 antialiased selection:bg-emerald-400/20 selection:text-emerald-200">
        {children}
      </body>
    </html>
  );
}
