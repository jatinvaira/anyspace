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

export type DetectedProject = {
  project_type: string;
  label: string;
  runtime_kind: "auto" | "compose" | "process" | "static";
  template: string;
  start_cmd?: string | null;
  build_cmd?: string | null;
  compose_file?: string | null;
  suggested_ports: { local: number; remote: number }[];
  suggested_excludes: string[];
  detected_files: string[];
};

export async function detectProject(path: string): Promise<{
  ok: boolean;
  detected?: DetectedProject;
  message?: string;
}> {
  const res = await fetch(`${AGENT_BASE}/projects/detect`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ path }),
  });
  return res.json();
}

export async function fetchSystemInfo(): Promise<{
  os: string;
  arch: string;
  home: string;
  default_identity_file: string;
}> {
  const res = await fetch(`${AGENT_BASE}/system/info`);
  return res.json();
}

export async function createWorkspace(payload: Record<string, unknown>) {
  const res = await fetch(`${AGENT_BASE}/workspaces`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(payload),
  });
  return res.json();
}

export async function deleteWorkspace(name: string) {
  const res = await fetch(`${AGENT_BASE}/workspaces/${encodeURIComponent(name)}`, {
    method: "DELETE",
  });
  return res.json();
}
