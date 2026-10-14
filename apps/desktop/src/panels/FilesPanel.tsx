import { useState } from "react";
import { dispatch } from "../api/agent";
import { describeAgentError } from "../lib/errorCodes";
import { Alert } from "../visual/Alert";
import { Button } from "../visual/Button";
import { SpotlightCard } from "../visual/SpotlightCard";

type Entry = { name: string; is_dir: boolean };

function maskName(name: string) {
  if (name === ".env" || name.endsWith(".pem")) return "[redacted]";
  return name;
}

export function FilesPanel({ workspaceName }: { workspaceName: string }) {
  const [path, setPath] = useState("");
  const [entries, setEntries] = useState<Entry[]>([]);
  const [error, setError] = useState<string | null>(null);
  const [notice, setNotice] = useState<string | null>(null);

  const list = async (relative = path) => {
    setError(null);
    setNotice(null);
    const resp = await dispatch("file.list", {
      name: workspaceName,
      relative_path: relative,
    });
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
      return;
    }
    setPath(relative);
    setEntries(resp.data?.entries ?? []);
  };

  const download = async (name: string) => {
    const rel = path ? `${path}/${name}` : name;
    const resp = await dispatch("file.get", {
      name: workspaceName,
      relative_path: rel,
    });
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
      return;
    }
    setNotice(`Downloaded ${rel} (${resp.data?.size ?? 0} bytes)`);
  };

  const upload = async (file: File) => {
    const rel = path ? `${path}/${file.name}` : file.name;
    const buf = await file.arrayBuffer();
    const b64 = btoa(String.fromCharCode(...new Uint8Array(buf)));
    const resp = await dispatch("file.put", {
      name: workspaceName,
      relative_path: rel,
      content_base64: b64,
    });
    if (resp.ok === false) {
      setError(describeAgentError(resp.code, resp.message));
      return;
    }
    setNotice(`Uploaded ${rel}`);
    list(path);
  };

  return (
    <SpotlightCard title="Files">
      {error && <Alert tone="error">{error}</Alert>}
      {notice && <Alert tone="info">{notice}</Alert>}
      <p className="text-xs text-slate-500">/{path || ""}</p>
      <div className="mt-2 flex flex-wrap gap-2">
        <Button onClick={() => list("")}>Refresh root</Button>
        <label className="cursor-pointer rounded-md border border-slate-600 px-3 py-1.5 text-sm">
          Upload
          <input
            type="file"
            className="hidden"
            onChange={(e) => {
              const f = e.target.files?.[0];
              if (f) upload(f);
            }}
          />
        </label>
      </div>
      <ul className="mt-3 max-h-48 space-y-1 overflow-auto text-sm text-slate-300">
        {entries.map((e) => (
          <li key={e.name} className="flex items-center justify-between gap-2">
            <button
              type="button"
              className="text-left hover:text-accent"
              onClick={() => e.is_dir && list(path ? `${path}/${e.name}` : e.name)}
            >
              {e.is_dir ? "📁" : "📄"} {maskName(e.name)}
            </button>
            {!e.is_dir && <Button onClick={() => download(e.name)}>Get</Button>}
          </li>
        ))}
      </ul>
    </SpotlightCard>
  );
}
