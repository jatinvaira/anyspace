import { useCallback, useEffect, useState } from "react";
import { dispatch } from "../api/agent";

type Observed = "running" | "stopped" | "unknown" | "starting" | "unhealthy";

export function useOptimisticWorkspace(name: string) {
  const [desired, setDesired] = useState<"running" | "stopped">("stopped");
  const [observed, setObserved] = useState<Observed>("unknown");
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const reconcile = useCallback(async () => {
    const resp = await dispatch("workspace.status", { name });
    if (resp.observed) {
      setObserved(resp.observed as Observed);
    }
    setPending(Boolean(resp.data?.pending));
  }, [name]);

  useEffect(() => {
    reconcile();
    const id = setInterval(reconcile, 5000);
    return () => clearInterval(id);
  }, [reconcile]);

  const start = async () => {
    setDesired("running");
    setPending(true);
    setError(null);
    const resp = await dispatch("workspace.start", {
      name,
      idempotency_key: `${name}-${Date.now()}`,
    });
    if (resp.ok === false) {
      setError(resp.message ?? resp.code ?? "failed");
      setObserved("unknown");
      setPending(false);
      return;
    }
    if (resp.observed) {
      setObserved(resp.observed as Observed);
    } else {
      setObserved("unknown");
    }
    setPending(false);
  };

  const stop = async () => {
    setDesired("stopped");
    setPending(true);
    setError(null);
    const resp = await dispatch("workspace.stop", { name });
    if (resp.ok === false) {
      setError(resp.message ?? resp.code ?? "failed");
      setObserved("unknown");
      setPending(false);
      return;
    }
    if (resp.observed) {
      setObserved(resp.observed as Observed);
    } else {
      setObserved("unknown");
    }
    setPending(false);
  };

  return { desired, observed, pending, error, start, stop };
}
