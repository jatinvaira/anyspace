import { useState } from "react";
import { dispatch } from "../api/agent";
import { useAgentEvents } from "../hooks/useAgentEvents";
import { describeAgentError } from "../lib/errorCodes";
import { Alert } from "../visual/Alert";
import { Button } from "../visual/Button";
import { SpotlightCard } from "../visual/SpotlightCard";

type PreviewRow = { path: string; action: string; reason?: string };

export function SyncPanel({ workspaceName }: { workspaceName: string }) {
  const [rows, setRows] = useState<PreviewRow[]>([]);
  const [hadDeletions, setHadDeletions] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [pushing, setPushing] = useState(false);
  const { syncProgress } = useAgentEvents();

  const preview = async () => {
    setError(null);
    const resp = await dispatch("sync.preview", { name: workspaceName });
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
      return;
    }
    setRows(resp.data?.paths ?? []);
    setHadDeletions(Boolean(resp.data?.had_deletions));
  };

  const push = async (deleteConfirmed = false) => {
    setPushing(true);
    setError(null);
    const resp = await dispatch("sync.push", {
      name: workspaceName,
      delete_confirmed: deleteConfirmed,
    });
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
    }
    setPushing(false);
  };

  const cancel = async () => {
    await dispatch("sync.cancel", { name: workspaceName });
    setPushing(false);
  };

  return (
    <SpotlightCard title="Sync">
      <p className="text-sm text-slate-400">Preview is dry-run. Remote delete requires preview + confirm.</p>
      {error && <Alert tone="error">{error}</Alert>}
      {(pushing || syncProgress) && (
        <Alert tone="info">Transfer: {syncProgress ?? "in progress…"}</Alert>
      )}
      <div className="mt-3 flex flex-wrap gap-2">
        <Button variant="primary" onClick={preview} disabled={pushing}>Preview</Button>
        <Button onClick={() => push(false)} disabled={pushing}>Push</Button>
        {hadDeletions && (
          <Button onClick={() => push(true)} disabled={pushing}>Push with delete</Button>
        )}
        <Button onClick={cancel} disabled={!pushing}>Cancel</Button>
      </div>
      {rows.length > 0 && (
        <table className="mt-3 w-full text-left text-xs text-slate-400">
          <thead>
            <tr>
              <th className="p-1">Path</th>
              <th className="p-1">Action</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.path}>
                <td className="p-1 font-mono">{r.path}</td>
                <td className="p-1">{r.action}</td>
              </tr>
            ))}
          </tbody>
        </table>
      )}
    </SpotlightCard>
  );
}
