import { useEffect, useState } from "react";
import {
  createWorkspace,
  detectProject,
  fetchSystemInfo,
  type DetectedProject,
} from "../api/agent";
import { Alert } from "../visual/Alert";
import { Badge } from "../visual/Badge";
import { Button } from "../visual/Button";

type Props = {
  open: boolean;
  onClose: () => void;
  onCreated: (name: string) => void;
};

export function WorkspaceWizard({ open, onClose, onCreated }: Props) {
  const [name, setName] = useState("");
  const [sourcePath, setSourcePath] = useState("");
  const [detected, setDetected] = useState<DetectedProject | null>(null);
  const [detecting, setDetecting] = useState(false);

  const [runtimeKind, setRuntimeKind] = useState<"auto" | "compose" | "process" | "static">("auto");
  const [template, setTemplate] = useState("generic");
  const [startCmd, setStartCmd] = useState("");
  const [composeFile, setComposeFile] = useState("");
  const [memory, setMemory] = useState("2g");
  const [cpus, setCpus] = useState("2");

  const [host, setHost] = useState("");
  const [user, setUser] = useState("ubuntu");
  const [port, setPort] = useState("22");
  const [identityFile, setIdentityFile] = useState("~/.ssh/id_ed25519");
  const [jumpHost, setJumpHost] = useState("");

  const [portsText, setPortsText] = useState("8080:8080");
  const [excludesText, setExcludesText] = useState(".git, .env");

  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    fetchSystemInfo()
      .then((info) => {
        if (info.default_identity_file) {
          setIdentityFile(info.default_identity_file);
        }
      })
      .catch(() => {});
  }, [open]);

  if (!open) return null;

  const handleDetect = async () => {
    if (!sourcePath.trim()) {
      setError("Enter a local project folder path first.");
      return;
    }
    setError(null);
    setDetecting(true);
    try {
      const res = await detectProject(sourcePath.trim());
      if (!res.ok || !res.detected) {
        setError(res.message ?? "Could not inspect folder");
      } else {
        const d = res.detected;
        setDetected(d);
        setRuntimeKind(d.runtime_kind);
        setTemplate(d.template);
        setStartCmd(d.start_cmd ?? "");
        setComposeFile(d.compose_file ?? "");
        if (d.suggested_ports.length > 0) {
          setPortsText(d.suggested_ports.map((p) => `${p.local}:${p.remote}`).join(", "));
        }
        if (d.suggested_excludes.length > 0) {
          setExcludesText(d.suggested_excludes.join(", "));
        }
        if (!name.trim()) {
          const base = sourcePath
            .trim()
            .replace(/[\\/]+$/, "")
            .split(/[\\/]/)
            .pop()
            ?.toLowerCase()
            .replace(/[^a-z0-9-]+/g, "-")
            .replace(/^-+|-+$/g, "")
            .slice(0, 40);
          if (base && /^[a-z]/.test(base)) setName(base);
        }
      }
    } catch (e) {
      setError(String(e));
    } finally {
      setDetecting(false);
    }
  };

  const parsePorts = () => {
    return portsText
      .split(",")
      .map((s) => s.trim())
      .filter(Boolean)
      .map((pair) => {
        const [l, r] = pair.split(":").map((x) => Number(x.trim()));
        return { local: l || 8080, remote: r || l || 8080 };
      })
      .filter((p) => p.local > 0 && p.remote > 0);
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setSubmitting(true);
    try {
      const excludes = excludesText
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean);
      const res = await createWorkspace({
        name: name.trim().toLowerCase(),
        source_path: sourcePath.trim(),
        host: host.trim(),
        user: user.trim(),
        port: Number(port) || 22,
        identity_file: identityFile.trim(),
        jump_host: jumpHost.trim() || null,
        runtime_kind: runtimeKind,
        template: template.trim() || "generic",
        memory: memory.trim() || "2g",
        cpus: Number(cpus) || 2,
        start_cmd: startCmd.trim() || null,
        compose_file: composeFile.trim() || null,
        ports: parsePorts(),
        exclude: excludes,
      });
      if (!res.ok) {
        setError(res.message ?? "Failed to create workspace");
      } else {
        onCreated(name.trim().toLowerCase());
        onClose();
      }
    } catch (err) {
      setError(String(err));
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/75 p-4 backdrop-blur-sm">
      <div className="max-h-[90vh] w-full max-w-2xl overflow-y-auto rounded-2xl border border-slate-700/80 bg-panel p-6 shadow-2xl">
        <div className="mb-5 flex items-center justify-between">
          <div>
            <h2 className="text-lg font-semibold text-slate-100">Create Workspace</h2>
            <p className="text-xs text-slate-400">
              Works with Docker Compose, Node.js, Python, Rust, Go, Makefile, or static projects on Windows &amp; Linux.
            </p>
          </div>
          <Button onClick={onClose}>Close</Button>
        </div>

        {error && (
          <div className="mb-4">
            <Alert tone="error">{error}</Alert>
          </div>
        )}

        <form onSubmit={handleSubmit} className="space-y-5">
          {/* Source & Auto-detect */}
          <div className="rounded-xl border border-slate-800 bg-surface/60 p-4 space-y-3">
            <div className="flex items-center justify-between">
              <span className="text-xs font-semibold uppercase tracking-wider text-slate-400">
                1. Local Project
              </span>
              {detected && <Badge tone="ok">{detected.label}</Badge>}
            </div>
            <div className="flex gap-2">
              <input
                required
                placeholder="e.g. C:\projects\myapp or /home/user/projects/myapp"
                className="flex-1 rounded-lg border border-slate-700 bg-slate-900 px-3 py-2 text-sm text-slate-100 placeholder:text-slate-600 focus:border-accent focus:outline-none"
                value={sourcePath}
                onChange={(e) => setSourcePath(e.target.value)}
              />
              <Button onClick={handleDetect} disabled={detecting}>
                {detecting ? "Detecting…" : "Auto-Detect"}
              </Button>
            </div>
            {detected && detected.detected_files.length > 0 && (
              <p className="text-[11px] text-slate-400">
                Found: {detected.detected_files.join(", ")}
              </p>
            )}
            <div className="grid gap-3 sm:grid-cols-2">
              <div>
                <label className="mb-1 block text-xs text-slate-400">Workspace Name</label>
                <input
                  required
                  placeholder="my-app"
                  pattern="[a-z][a-z0-9-]{0,39}"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
                  value={name}
                  onChange={(e) => setName(e.target.value)}
                />
              </div>
              <div>
                <label className="mb-1 block text-xs text-slate-400">Runtime Mode</label>
                <select
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
                  value={runtimeKind}
                  onChange={(e) =>
                    setRuntimeKind(e.target.value as "auto" | "compose" | "process" | "static")
                  }
                >
                  <option value="auto">Auto-detect on host</option>
                  <option value="compose">Docker Compose</option>
                  <option value="process">Process / Custom Command</option>
                  <option value="static">Static / Files Only</option>
                </select>
              </div>
            </div>
            {(runtimeKind === "process" || runtimeKind === "auto") && (
              <div>
                <label className="mb-1 block text-xs text-slate-400">
                  Start Command (for Node / Python / Rust / Go / Custom)
                </label>
                <input
                  placeholder="e.g. npm run dev -- --host 0.0.0.0"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm font-mono text-slate-100 focus:border-accent focus:outline-none"
                  value={startCmd}
                  onChange={(e) => setStartCmd(e.target.value)}
                />
              </div>
            )}
            {runtimeKind === "compose" && (
              <div>
                <label className="mb-1 block text-xs text-slate-400">
                  Compose File (optional, relative to project root)
                </label>
                <input
                  placeholder="docker-compose.yml"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm font-mono text-slate-100 focus:border-accent focus:outline-none"
                  value={composeFile}
                  onChange={(e) => setComposeFile(e.target.value)}
                />
              </div>
            )}
          </div>

          {/* SSH Connection */}
          <div className="rounded-xl border border-slate-800 bg-surface/60 p-4 space-y-3">
            <span className="block text-xs font-semibold uppercase tracking-wider text-slate-400">
              2. Remote Linux Host (SSH)
            </span>
            <div className="grid gap-3 sm:grid-cols-3">
              <div className="sm:col-span-2">
                <label className="mb-1 block text-xs text-slate-400">Host / IP</label>
                <input
                  required
                  placeholder="192.168.1.50 or dev.example.com"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
                  value={host}
                  onChange={(e) => setHost(e.target.value)}
                />
              </div>
              <div>
                <label className="mb-1 block text-xs text-slate-400">Port</label>
                <input
                  type="number"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
                  value={port}
                  onChange={(e) => setPort(e.target.value)}
                />
              </div>
            </div>
            <div className="grid gap-3 sm:grid-cols-2">
              <div>
                <label className="mb-1 block text-xs text-slate-400">SSH User</label>
                <input
                  required
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
                  value={user}
                  onChange={(e) => setUser(e.target.value)}
                />
              </div>
              <div>
                <label className="mb-1 block text-xs text-slate-400">Jump Host (optional)</label>
                <input
                  placeholder="bastion@jump.example.com"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
                  value={jumpHost}
                  onChange={(e) => setJumpHost(e.target.value)}
                />
              </div>
            </div>
            <div>
              <label className="mb-1 block text-xs text-slate-400">Identity File (Private Key)</label>
              <input
                required
                className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm font-mono text-slate-100 focus:border-accent focus:outline-none"
                value={identityFile}
                onChange={(e) => setIdentityFile(e.target.value)}
              />
            </div>
          </div>

          {/* Ports & Sync */}
          <div className="rounded-xl border border-slate-800 bg-surface/60 p-4 space-y-3">
            <span className="block text-xs font-semibold uppercase tracking-wider text-slate-400">
              3. Ports, Sync &amp; Resources
            </span>
            <div className="grid gap-3 sm:grid-cols-2">
              <div>
                <label className="mb-1 block text-xs text-slate-400">
                  Port Forwards (local:remote)
                </label>
                <input
                  placeholder="5173:5173, 8080:8080"
                  className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm font-mono text-slate-100 focus:border-accent focus:outline-none"
                  value={portsText}
                  onChange={(e) => setPortsText(e.target.value)}
                />
              </div>
              <div className="grid grid-cols-2 gap-2">
                <div>
                  <label className="mb-1 block text-xs text-slate-400">Memory</label>
                  <input
                    className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100"
                    value={memory}
                    onChange={(e) => setMemory(e.target.value)}
                  />
                </div>
                <div>
                  <label className="mb-1 block text-xs text-slate-400">CPUs</label>
                  <input
                    type="number"
                    step="0.5"
                    className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm text-slate-100"
                    value={cpus}
                    onChange={(e) => setCpus(e.target.value)}
                  />
                </div>
              </div>
            </div>
            <div>
              <label className="mb-1 block text-xs text-slate-400">Sync Excludes</label>
              <input
                className="w-full rounded-lg border border-slate-700 bg-slate-900 px-3 py-1.5 text-sm font-mono text-slate-100"
                value={excludesText}
                onChange={(e) => setExcludesText(e.target.value)}
              />
            </div>
          </div>

          <div className="flex justify-end gap-2">
            <Button onClick={onClose}>Cancel</Button>
            <Button type="submit" variant="primary" disabled={submitting}>
              {submitting ? "Creating…" : "Create Workspace"}
            </Button>
          </div>
        </form>
      </div>
    </div>
  );
}
