import { Badge } from "../visual/Badge";

type Props = {
  workspaceName: string;
  connectionState: string;
  observed?: string;
};

export function StatusBar({ workspaceName, connectionState, observed }: Props) {
  const tone =
    connectionState === "connected"
      ? "ok"
      : connectionState === "offline" || connectionState === "failed"
        ? "warn"
        : "muted";
  return (
    <footer className="mb-4 flex flex-wrap items-center gap-3 rounded-lg border border-slate-800 bg-slate-900/50 px-4 py-2 text-xs text-slate-400">
      <span>Workspace: <strong className="text-slate-200">{workspaceName}</strong></span>
      <Badge tone={tone}>SSH {connectionState}</Badge>
      {observed && <Badge tone="muted">runtime {observed}</Badge>}
    </footer>
  );
}
