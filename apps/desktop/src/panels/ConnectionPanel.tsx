import { useEffect, useState } from "react";
import { dispatch } from "../api/agent";
import { useAgentEvents } from "../hooks/useAgentEvents";
import { describeAgentError } from "../lib/errorCodes";
import { Alert } from "../visual/Alert";
import { Button } from "../visual/Button";
import { SpotlightCard } from "../visual/SpotlightCard";

export function ConnectionPanel({ workspaceName }: { workspaceName: string }) {
  const { connectionState, setConnectionState } = useAgentEvents();
  const [state, setState] = useState(connectionState);
  const [error, setError] = useState<string | null>(null);
  const [trustLine, setTrustLine] = useState<string | null>(null);

  useEffect(() => {
    setState(connectionState);
  }, [connectionState]);

  const connect = async (acceptLine?: string) => {
    setError(null);
    setState("connecting");
    const resp = await dispatch("connection.connect", {
      profile_id: workspaceName,
      accept_host_key_line: acceptLine,
    });
    if (resp.code === "host_key_unknown") {
      setTrustLine(resp.data?.keyscan ?? null);
      setError(describeAgentError(resp.code, resp.message));
      setState("awaiting_trust");
      return;
    }
    if (resp.code === "host_key_changed") {
      setError(describeAgentError(resp.code, resp.message));
      setState("failed");
      return;
    }
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
      setState("failed");
      return;
    }
    setState("connected");
    setConnectionState("connected");
    setTrustLine(null);
  };

  const test = async () => {
    setError(null);
    const resp = await dispatch("connection.test", { profile_id: workspaceName });
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
    } else {
      setError(null);
    }
  };

  const disconnect = async () => {
    await dispatch("connection.disconnect", { profile_id: workspaceName });
    setState("disconnected");
    setConnectionState("disconnected");
  };

  return (
    <SpotlightCard title="Connection">
      <p className="text-sm text-slate-300">State: {state}</p>
      {error && <Alert tone="error">{error}</Alert>}
      <div className="mt-3 flex flex-wrap gap-2">
        <Button variant="primary" onClick={() => connect()} disabled={state === "connecting"}>
          Connect
        </Button>
        <Button onClick={test}>Test</Button>
        {trustLine && (
          <Button onClick={() => connect(trustLine)}>Trust host key</Button>
        )}
        <Button onClick={disconnect}>Disconnect</Button>
      </div>
    </SpotlightCard>
  );
}
