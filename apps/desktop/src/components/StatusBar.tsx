import { Badge } from "../visual/Badge";

type Props = {
  workspaceName: string;
  connectionState: string;
  observed?: string;
  runtimeKind?: string;
  template?: string;
};

export function StatusBar({
  workspaceName,
  connectionState,
  observed,
  runtimeKind,
  template,
}: Props) {
  const connTone =
    connectionState === "connected"
      ? "ok"
      : connectionState === "offline" || connectionState === "failed"
        ? "warn"
        : "muted";
  const rtTone =
    observed === "running"
      ? "ok"
      : observed === "unknown" || observed === "unhealthy"
        ? "warn"
        : "muted";

  return (
    <div className="mb-5 flex flex-wrap items-center justify-between gap-3 rounded-xl border border-slate-800/90 bg-panel/80 px-4 py-2.5 text-xs text-slate-400">
      <div className="flex flex-wrap items-center gap-2.5">
        <span>
          Workspace: <strong className="text-slate-100">{workspaceName}</strong>
        </span>
        {template && (
          <Badge tone="muted">
            {template}
            {runtimeKind && runtimeKind !== "auto" ? ` (${runtimeKind})` : ""}
          </Badge>
        )}
      </div>
      <div className="flex flex-wrap items-center gap-2">
        <Badge tone={connTone}>SSH {connectionState}</Badge>
        {observed && <Badge tone={rtTone}>runtime {observed}</Badge>}
      </div>
    </div>
  );
}
