import { useEffect, useState } from "react";
import { dispatch, fetchWorkspaceConfig } from "../api/agent";
import { Badge } from "../visual/Badge";
import { SpotlightCard } from "../visual/SpotlightCard";
import { Button } from "../visual/Button";
import { useOptimisticWorkspace } from "../hooks/useOptimisticWorkspace";

type ServiceCheck = { name?: string; state?: string; ok?: boolean };
type RuntimeMeta = {
  kind?: string;
  template?: string;
  startCmd?: string | null;
  composeFile?: string | null;
  memory?: string;
  cpus?: number;
};

export function RuntimePanel({ workspaceName }: { workspaceName: string }) {
  const { desired, observed, pending, error, start, stop } =
    useOptimisticWorkspace(workspaceName);
  const [services, setServices] = useState<ServiceCheck[]>([]);
  const [meta, setMeta] = useState<RuntimeMeta | null>(null);

  const refresh = async () => {
    const resp = await dispatch("workspace.status", { name: workspaceName });
    const checks = resp.data?.services?.checks ?? [];
    setServices(checks);
  };

  useEffect(() => {
    fetchWorkspaceConfig(workspaceName)
      .then((cfg) => setMeta(cfg.runtime ?? null))
      .catch(() => setMeta(null));
    refresh();
    const id = setInterval(refresh, 8000);
    return () => clearInterval(id);
  }, [workspaceName]);

  const restart = async () => {
    await dispatch("workspace.restart", { name: workspaceName });
    refresh();
  };

  return (
    <SpotlightCard title="Runtime">
      <div className="flex flex-wrap items-center gap-2 text-sm text-slate-300">
        <span>
          Desired: <strong>{desired}</strong> · Observed: <strong>{observed}</strong>
          {pending ? " · pending…" : ""}
        </span>
        {meta?.kind && <Badge tone="muted">{meta.kind}</Badge>}
        {meta?.template && <Badge tone="muted">{meta.template}</Badge>}
      </div>
      {meta?.startCmd && (
        <p className="mt-2 truncate rounded bg-slate-900/80 px-2.5 py-1 font-mono text-xs text-slate-400">
          $ {meta.startCmd}
        </p>
      )}
      {error && <p className="mt-2 text-sm text-amber-400">{error}</p>}
      <div className="mt-3 flex flex-wrap gap-2">
        <Button variant="primary" onClick={start} disabled={pending}>
          Start
        </Button>
        <Button onClick={stop} disabled={pending}>
          Stop
        </Button>
        <Button onClick={restart} disabled={pending}>
          Restart
        </Button>
      </div>
      {services.length > 0 && (
        <ul className="mt-3 space-y-1 text-xs text-slate-400">
          {services.map((s, i) => (
            <li key={i}>
              {s.name ?? "service"} — {s.state ?? "?"} {s.ok ? "✓" : "✗"}
            </li>
          ))}
        </ul>
      )}
    </SpotlightCard>
  );
}
