import { useEffect, useState } from "react";
import { dispatch } from "../api/agent";
import { SpotlightCard } from "../visual/SpotlightCard";
import { Button } from "../visual/Button";
import { useOptimisticWorkspace } from "../hooks/useOptimisticWorkspace";

type ServiceCheck = { name?: string; state?: string; ok?: boolean };

export function RuntimePanel({ workspaceName }: { workspaceName: string }) {
  const { desired, observed, pending, error, start, stop } =
    useOptimisticWorkspace(workspaceName);
  const [services, setServices] = useState<ServiceCheck[]>([]);

  const refresh = async () => {
    const resp = await dispatch("workspace.status", { name: workspaceName });
    const checks = resp.data?.services?.checks ?? [];
    setServices(checks);
  };

  useEffect(() => {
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
      <p className="text-sm text-slate-300">
        Desired: {desired} · Observed: {observed}
        {pending ? " · pending…" : ""}
      </p>
      {error && <p className="mt-2 text-sm text-amber-400">{error}</p>}
      <div className="mt-3 flex flex-wrap gap-2">
        <Button variant="primary" onClick={start} disabled={pending}>Start</Button>
        <Button onClick={stop} disabled={pending}>Stop</Button>
        <Button onClick={restart} disabled={pending}>Restart</Button>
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
