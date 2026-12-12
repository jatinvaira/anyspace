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
    <html lang="en" className={`${sans.variable} ${mono.variable}`}>
      <body className="min-h-screen bg-[#faf9f6] font-sans text-[#111318] antialiased selection:bg-blue-600/15 selection:text-blue-900">
        {children}
      </body>
    </html>
  );
}
