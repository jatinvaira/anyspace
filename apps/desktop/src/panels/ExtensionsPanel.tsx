import { useEffect, useState } from "react";
import { SpotlightCard } from "../visual/SpotlightCard";
import { Button } from "../visual/Button";
import { Alert } from "../visual/Alert";

const AGENT_BASE = "http://127.0.0.1:9477";

export function ExtensionsPanel(_props: { workspaceName: string }) {
  const [skills, setSkills] = useState<string[]>([]);
  const [notice, setNotice] = useState<string | null>(null);

  useEffect(() => {
    fetch(`${AGENT_BASE}/extensions/skills`)
      .then((r) => r.json())
      .then((d) => setSkills(d.skills ?? []));
  }, []);

  const writePresets = async () => {
    const res = await fetch(`${AGENT_BASE}/extensions/presets`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({ command: "anyspace-agent" }),
    });
    if (res.ok) {
      setNotice("Presets written to ~/.anyspace/presets/");
    }
  };

  return (
    <SpotlightCard title="Extensions / MCP">
      {notice && <Alert tone="info">{notice}</Alert>}
      <p className="text-sm text-slate-400">
        MCP uses the same allowlist as the desktop. Skills:{" "}
        {skills.length ? skills.join(", ") : "none yet"}
      </p>
      <Button className="mt-3" onClick={writePresets}>
        Write Cursor / Claude presets
      </Button>
    </SpotlightCard>
  );
}
