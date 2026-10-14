import { useState } from "react";
import { fetchDiagnosticsBundle, fetchDiagnose } from "../api/agent";
import { Alert } from "../visual/Alert";
import { Button } from "../visual/Button";
import { SpotlightCard } from "../visual/SpotlightCard";

export function DiagnosticsPanel({ workspaceName }: { workspaceName: string }) {
  const [report, setReport] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [pending, setPending] = useState(false);

  const runDiagnose = async () => {
    setPending(true);
    setError(null);
    try {
      const data = await fetchDiagnose(workspaceName);
      setReport(JSON.stringify(data, null, 2));
      if (data.ok === false) {
        setError("Some checks failed — fix items marked ok: false");
      }
    } catch (e) {
      setError(String(e));
    }
    setPending(false);
  };

  const exportBundle = async () => {
    setPending(true);
    const bundle = await fetchDiagnosticsBundle(workspaceName);
    setReport(JSON.stringify(bundle, null, 2));
    setPending(false);
  };

  return (
    <SpotlightCard title="Diagnostics">
      {error && <Alert tone="warn">{error}</Alert>}
      <div className="flex gap-2">
        <Button variant="primary" disabled={pending} onClick={runDiagnose}>
          Run diagnose
        </Button>
        <Button disabled={pending} onClick={exportBundle}>Export bundle</Button>
      </div>
      {report && (
        <pre className="mt-3 max-h-48 overflow-auto text-xs text-slate-400">{report}</pre>
      )}
    </SpotlightCard>
  );
}
