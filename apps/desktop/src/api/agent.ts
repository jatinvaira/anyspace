const AGENT_BASE = "http://127.0.0.1:9477";

export async function dispatch(operation: string, input: Record<string, unknown>) {
  const res = await fetch(`${AGENT_BASE}/dispatch`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ operation, input }),
  });
  return res.json();
}

export async function fetchLayout() {
  const res = await fetch(`${AGENT_BASE}/layout`);
  return res.json();
}

export async function saveLayout(layout: unknown) {
  await fetch(`${AGENT_BASE}/layout`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(layout),
  });
}

export async function healthCheck(): Promise<{ ok: boolean; version?: string }> {
  const res = await fetch(`${AGENT_BASE}/health`);
  return res.json();
}

export async function fetchWorkspaces(): Promise<{ workspaces: string[] }> {
  const res = await fetch(`${AGENT_BASE}/workspaces`);
  return res.json();
}

export async function fetchDiagnose(name: string) {
  const res = await fetch(`${AGENT_BASE}/workspaces/${encodeURIComponent(name)}/diagnose`);
  return res.json();
}

export async function fetchDiagnosticsBundle(workspace: string) {
  const res = await fetch(`${AGENT_BASE}/diagnostics/bundle`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ workspace }),
  });
  return res.json();
}

export async function fetchWorkspaceConfig(name: string) {
  const res = await fetch(`${AGENT_BASE}/workspaces/${encodeURIComponent(name)}`);
  return res.json();
}
