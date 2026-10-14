import { useCallback, useEffect, useState } from "react";
import { dispatch } from "../api/agent";
import { SpotlightCard } from "../visual/SpotlightCard";
import { Button } from "../visual/Button";
import { Alert } from "../visual/Alert";

export function LogsPanel({ workspaceName }: { workspaceName: string }) {
  const [logs, setLogs] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [service, setService] = useState("");
  const [auto, setAuto] = useState(false);

  const tail = useCallback(async () => {
    setError(null);
    const resp = await dispatch("workspace.logs", {
      name: workspaceName,
      service,
      tail: 100,
    });
    if (resp.ok === false) {
      setError(resp.message ?? resp.code ?? "unavailable");
      setLogs("");
      return;
    }
    setLogs(resp.data?.logs ?? "");
  }, [workspaceName, service]);

  useEffect(() => {
    if (!auto) return;
    const id = setInterval(() => {
      tail();
    }, 4000);
    return () => clearInterval(id);
  }, [auto, tail]);

  return (
    <SpotlightCard title="Logs">
      <div className="flex flex-wrap gap-2">
        <input
          className="rounded border border-slate-600 bg-transparent px-2 py-1 text-sm"
          placeholder="service (optional)"
          value={service}
          onChange={(e) => setService(e.target.value)}
        />
        <Button onClick={tail}>Tail</Button>
        <Button onClick={() => setAuto((a) => !a)}>{auto ? "Pause" : "Auto-tail"}</Button>
      </div>
      {error && <Alert tone="warn">{error}</Alert>}
      {logs && (
        <pre className="mt-3 max-h-48 overflow-auto text-xs text-slate-400">{logs}</pre>
      )}
    </SpotlightCard>
  );
}
