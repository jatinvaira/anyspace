import { useEffect, useState } from "react";
import { dispatch } from "../api/agent";
import { SpotlightCard } from "../visual/SpotlightCard";
import { Alert } from "../visual/Alert";

export function TelemetryPanel({ workspaceName }: { workspaceName: string }) {
  const [status, setStatus] = useState<"loading" | "ok" | "unavailable">("loading");
  const [sample, setSample] = useState<Record<string, number | string>>({});

  useEffect(() => {
    const tick = async () => {
      const resp = await dispatch("telemetry.sample", { profile_id: workspaceName });
      if (resp.observed === "unavailable" || resp.data?.status === "unavailable") {
        setStatus("unavailable");
        setSample({});
        return;
      }
      setStatus("ok");
      setSample(resp.data ?? {});
    };
    tick();
    const id = setInterval(tick, 2000);
    return () => clearInterval(id);
  }, [workspaceName]);

  return (
    <SpotlightCard title="Telemetry">
      {status === "loading" && <p className="text-sm text-slate-400">Sampling…</p>}
      {status === "unavailable" && (
        <Alert tone="warn">unavailable — not connected or runner down</Alert>
      )}
      {status === "ok" && (
        <dl className="grid grid-cols-2 gap-2 text-sm text-slate-300">
          <div>CPU</div>
          <div>{Number(sample.cpu_percent ?? 0).toFixed(1)}%</div>
          <div>Memory</div>
          <div>{Number(sample.memory_percent ?? 0).toFixed(1)}%</div>
          <div>Disk</div>
          <div>{Number(sample.disk_percent ?? 0).toFixed(1)}%</div>
          <div>Net RX/TX</div>
          <div>
            {Number(sample.network_rx_kbps ?? 0).toFixed(0)} /{" "}
            {Number(sample.network_tx_kbps ?? 0).toFixed(0)} kbps
          </div>
        </dl>
      )}
    </SpotlightCard>
  );
}
