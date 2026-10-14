const BASE = "http://127.0.0.1:9477";

async function catalogFetch(path: string, init?: RequestInit) {
  const res = await fetch(`${BASE}${path}`, init);
  if (!res.ok && res.status !== 404) {
    throw new Error(`catalog ${path}: ${res.status}`);
  }
  if (path === "/catalog/export") {
    return res.arrayBuffer();
  }
  return res.json();
}

export async function fetchCatalogMeta() {
  return catalogFetch("/catalog/meta");
}

export async function patchCatalogMeta(body: Record<string, unknown>) {
  return catalogFetch("/catalog/meta", {
    method: "PATCH",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
}

export async function listCatalogResources() {
  return catalogFetch("/resources");
}

export async function createCatalogResource(body: {
  kind: string;
  name: string;
  config: Record<string, unknown>;
}) {
  return catalogFetch("/resources", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
}

export async function resourceAction(
  id: string,
  action: string,
  body: Record<string, unknown> = {},
) {
  return catalogFetch(`/resources/${id}/actions/${action}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
  });
}

export async function listCatalogProjects() {
  return catalogFetch("/projects");
}

export async function createCatalogProject(name: string, kind?: string) {
  return catalogFetch("/projects", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ name, kind }),
  });
}

export async function assignResource(projectId: string, resourceId: string) {
  return catalogFetch("/bindings", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ project_id: projectId, resource_id: resourceId }),
  });
}

export async function writeSecret(value: string) {
  return catalogFetch("/secrets", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ value }),
  });
}

export async function listCatalogUsers() {
  return catalogFetch("/users");
}

export async function createCatalogUser(displayName: string, role: string) {
  return catalogFetch("/users", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ display_name: displayName, role }),
  });
}

export async function fetchUtilities() {
  return catalogFetch("/utilities");
}

export async function sshGenerateKey() {
  return catalogFetch("/ssh/keys/generate", { method: "POST" });
}

export async function exportCatalogBundle(): Promise<ArrayBuffer> {
  return catalogFetch("/catalog/export") as Promise<ArrayBuffer>;
}

export async function importCatalogBundle(data: ArrayBuffer) {
  return catalogFetch("/catalog/import", {
    method: "POST",
    body: data,
  });
}
