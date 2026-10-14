import { useCallback, useEffect, useState, type ReactNode } from "react";
import { healthCheck } from "../api/agent";
import { Button } from "../visual/Button";

export function AgentGate({ children }: { children: ReactNode }) {
  const [ok, setOk] = useState<boolean | null>(null);
  const [version, setVersion] = useState<string>("");

  const probe = useCallback(async () => {
    try {
      const h = await healthCheck();
      setOk(Boolean(h.ok));
      setVersion(h.version ?? "");
    } catch {
      setOk(false);
    }
  }, []);

  useEffect(() => {
    probe();
    const id = setInterval(probe, 3000);
    return () => clearInterval(id);
  }, [probe]);

  if (ok === null) {
    return (
      <div className="flex min-h-screen items-center justify-center text-slate-400">
        Connecting to local agent…
      </div>
    );
  }

  if (!ok) {
    return (
      <div className="flex min-h-screen flex-col items-center justify-center gap-4 p-8 text-center">
        <h1 className="text-xl font-semibold text-slate-200">Local agent not running</h1>
        <p className="max-w-md text-sm text-slate-400">
          Start <code className="text-accent">anyspace-agent</code> on{" "}
          <code>127.0.0.1:9477</code>, or restart the desktop app to spawn it
          automatically.
        </p>
        <Button variant="primary" onClick={probe}>Retry</Button>
      </div>
    );
  }

  return (
    <>
      {version && (
        <div className="fixed bottom-2 right-2 z-50 text-[10px] text-slate-600">
          agent {version}
        </div>
      )}
      {children}
    </>
  );
}
