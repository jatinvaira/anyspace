import { useEffect, useState } from "react";
import { dispatch, fetchWorkspaceConfig } from "../api/agent";
import { useAgentEvents } from "../hooks/useAgentEvents";
import { Alert } from "../visual/Alert";
import { Button } from "../visual/Button";
import { EmptyState } from "../visual/EmptyState";
import { SpotlightCard } from "../visual/SpotlightCard";

type Port = { local: number; remote: number };

export function TunnelsPanel({ workspaceName }: { workspaceName: string }) {
  const [ports, setPorts] = useState<Port[]>([]);
  const [open, setOpen] = useState<Record<string, boolean>>({});
  const [error, setError] = useState<string | null>(null);
  const { connectionState } = useAgentEvents();

  useEffect(() => {
    fetchWorkspaceConfig(workspaceName).then((cfg) => {
      setPorts(cfg.ports ?? []);
    });
  }, [workspaceName]);

  const tunnelId = (p: Port) => `${workspaceName}-${p.local}-${p.remote}`;

  const openTunnel = async (p: Port) => {
    setError(null);
    const resp = await dispatch("tunnel.open", {
      workspace: workspaceName,
      local_port: p.local,
      remote_port: p.remote,
    });
    if (resp.ok === false) {
      setError(resp.message ?? resp.code);
      return;
    }
    setOpen((o) => ({ ...o, [tunnelId(p)]: true }));
  };

  const closeTunnel = async (p: Port) => {
    await dispatch("tunnel.close", { tunnel_id: tunnelId(p) });
    setOpen((o) => ({ ...o, [tunnelId(p)]: false }));
  };

  return (
    <SpotlightCard title="Tunnels">
      {connectionState === "offline" && (
        <Alert tone="warn">Connection offline — tunnels will restore after reconnect.</Alert>
      )}
      {error && <Alert tone="error">{error}</Alert>}
      {ports.length === 0 ? (
        <EmptyState
          title="No ports in workspace"
          hint="Add ports: to your workspace YAML"
        />
      ) : (
        <ul className="mt-2 space-y-2 text-sm text-slate-300">
          {ports.map((p) => (
            <li key={tunnelId(p)} className="flex flex-wrap items-center gap-2">
              <span>
                {p.local} → {p.remote}{" "}
                <a
                  className="text-accent hover:underline"
                  href={`http://127.0.0.1:${p.local}`}
                >
                  open
                </a>
              </span>
              {open[tunnelId(p)] ? (
                <Button onClick={() => closeTunnel(p)}>Close</Button>
              ) : (
                <Button variant="primary" onClick={() => openTunnel(p)}>Open</Button>
              )}
            </li>
          ))}
        </ul>
      )}
    </SpotlightCard>
  );
}
