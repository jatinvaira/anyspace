import { useCallback, useEffect, useState } from "react";
import {
  assignResource,
  createCatalogProject,
  createCatalogResource,
  createCatalogUser,
  exportCatalogBundle,
  fetchCatalogMeta,
  fetchUtilities,
  importCatalogBundle,
  listCatalogProjects,
  listCatalogResources,
  listCatalogUsers,
  patchCatalogMeta,
  resourceAction,
  sshGenerateKey,
  writeSecret,
} from "../api/catalog";
import { Alert } from "../visual/Alert";
import { Button } from "../visual/Button";

type ResourceRow = {
  id: string;
  kind: string;
  name: string;
  config: Record<string, unknown>;
};

const RESOURCE_KINDS = [
  { id: "folder", label: "Folder" },
  { id: "partition", label: "Partition / drive" },
  { id: "object_store", label: "S3 / R2" },
  { id: "host", label: "SSH host / VPS" },
  { id: "repository", label: "Git repository" },
  { id: "aws_account", label: "AWS account" },
  { id: "cloudflare_worker", label: "Cloudflare Worker" },
  { id: "schedule", label: "Cron schedule" },
  { id: "smtp", label: "SMTP" },
  { id: "email_api", label: "Email API" },
  { id: "openai", label: "OpenAI" },
  { id: "anthropic", label: "Anthropic" },
];

export function PlatformPanel({ workspaceName: _ws }: { workspaceName: string }) {
  const [tab, setTab] = useState<"resources" | "projects" | "people" | "device">("resources");
  const [resources, setResources] = useState<ResourceRow[]>([]);
  const [projects, setProjects] = useState<
    { id: string; name: string; resource_ids: string[] }[]
  >([]);
  const [users, setUsers] = useState<{ id: string; display_name: string; role: string }[]>([]);
  const [notice, setNotice] = useState<string | null>(null);
  const [theme, setTheme] = useState("dark");
  const [utilities, setUtilities] = useState<unknown[]>([]);

  const refresh = useCallback(async () => {
    const [r, p, u, m, util] = await Promise.all([
      listCatalogResources(),
      listCatalogProjects(),
      listCatalogUsers(),
      fetchCatalogMeta(),
      fetchUtilities(),
    ]);
    if (r.ok) setResources(r.resources as ResourceRow[]);
    if (p.ok) setProjects(p.projects as typeof projects);
    if (u.ok) setUsers(u.users as typeof users);
    if (m.ok && m.meta?.theme) setTheme(m.meta.theme as string);
    if (util.utilities) setUtilities(util.utilities as unknown[]);
  }, []);

  useEffect(() => {
    refresh().catch(() => setNotice("Could not load catalog (is the agent running?)"));
  }, [refresh]);

  const addResource = async (kind: string) => {
    const name = prompt("Resource name?");
    if (!name) return;
    let config: Record<string, unknown> = {};
    if (kind === "folder") {
      const path = prompt("Folder path");
      if (!path) return;
      config = { path };
    } else if (kind === "host") {
      config = {
        host: prompt("Host") ?? "",
        port: Number(prompt("Port", "22") ?? 22),
        user: prompt("SSH user") ?? "",
      };
    } else if (kind === "object_store") {
      const secret = prompt("Secret access key (stored in vault)");
      if (!secret) return;
      const ref = await writeSecret(secret);
      config = {
        endpoint: prompt("Endpoint URL") ?? "",
        bucket: prompt("Bucket") ?? "",
        region: prompt("Region", "auto") ?? "auto",
        access_key: prompt("Access key id") ?? "",
        secret_ref: ref.reference,
      };
    } else if (kind === "openai" || kind === "anthropic") {
      const key = prompt("API key");
      if (!key) return;
      const ref = await writeSecret(key);
      config = { api_key_ref: ref.reference };
    } else if (kind === "schedule") {
      config = {
        cron: prompt("Cron expression", "*/5 * * * *") ?? "*/5 * * * *",
        target: prompt("Target (noop, local_echo, or https URL)", "local_echo") ?? "local_echo",
      };
    } else if (kind === "repository") {
      config = { slug: prompt("owner/repo") ?? "" };
    } else if (kind === "smtp") {
      const pass = prompt("SMTP password");
      if (!pass) return;
      const ref = await writeSecret(pass);
      config = {
        host: prompt("SMTP host") ?? "",
        port: Number(prompt("Port", "587") ?? 587),
        from: prompt("From address") ?? "",
        password_ref: ref.reference,
      };
    }
    await createCatalogResource({ kind, name, config });
    setNotice(`Added ${name}`);
    refresh();
  };

  const testResource = async (id: string, kind: string) => {
    const action =
      kind === "host"
        ? "health"
        : kind === "object_store"
          ? "test"
          : kind === "repository"
            ? "gh_status"
            : kind === "openai" || kind === "anthropic"
              ? "test"
              : kind === "smtp" || kind === "email_api"
                ? "test"
                : kind === "folder"
                  ? "health"
                  : kind === "schedule"
                    ? "run_now"
                    : "health";
    const out = await resourceAction(id, action, {});
    setNotice(JSON.stringify(out));
  };

  const assignToProject = async (projectId: string) => {
    const resourceId = prompt("Resource ID to assign");
    if (!resourceId) return;
    await assignResource(projectId, resourceId);
    setNotice("Assigned");
    refresh();
  };

  const saveTheme = async (next: string) => {
    setTheme(next);
    await patchCatalogMeta({ theme: next });
    document.documentElement.dataset.theme = next;
  };

  return (
    <div className="space-y-4 text-sm text-slate-300">
      <div className="flex flex-wrap gap-2">
        {(["resources", "projects", "people", "device"] as const).map((t) => (
          <Button key={t} variant={tab === t ? "primary" : "ghost"} onClick={() => setTab(t)}>
            {t}
          </Button>
        ))}
      </div>
      {notice && <Alert>{notice}</Alert>}

      {tab === "resources" && (
        <div className="space-y-3">
          <div className="flex flex-wrap gap-2">
            {RESOURCE_KINDS.map((k) => (
              <Button key={k.id} variant="ghost" onClick={() => addResource(k.id)}>
                + {k.label}
              </Button>
            ))}
            <Button variant="ghost" onClick={() => sshGenerateKey().then((r) => setNotice(JSON.stringify(r)))}>
              Generate SSH key
            </Button>
          </div>
          <ul className="divide-y divide-slate-800 rounded border border-slate-800">
            {resources.map((r) => (
              <li key={r.id} className="flex items-center justify-between gap-2 p-2">
                <span>
                  <strong>{r.name}</strong>{" "}
                  <span className="text-slate-500">({r.kind})</span>
                </span>
                <Button variant="ghost" onClick={() => testResource(r.id, r.kind)}>Test</Button>
              </li>
            ))}
          </ul>
          <pre className="max-h-32 overflow-auto rounded bg-slate-900 p-2 text-xs">
            {JSON.stringify(utilities, null, 2)}
          </pre>
        </div>
      )}

      {tab === "projects" && (
        <div className="space-y-2">
          <Button
            onClick={async () => {
              const name = prompt("Project name");
              if (name) {
                await createCatalogProject(name, "general");
                refresh();
              }
            }}
          >
            New project
          </Button>
          <ul className="divide-y divide-slate-800 rounded border border-slate-800">
            {projects.map((p) => (
              <li key={p.id} className="flex justify-between p-2">
                <span>{p.name} ({p.resource_ids.length} resources)</span>
                <Button variant="ghost" onClick={() => assignToProject(p.id)}>Assign</Button>
              </li>
            ))}
          </ul>
        </div>
      )}

      {tab === "people" && (
        <div className="space-y-2">
          <Button
            onClick={async () => {
              const name = prompt("Display name");
              const role = prompt("Role: owner | operator | viewer", "operator") ?? "operator";
              if (name) {
                await createCatalogUser(name, role);
                refresh();
              }
            }}
          >
            Add user
          </Button>
          <ul className="divide-y divide-slate-800 rounded border border-slate-800">
            {users.map((u) => (
              <li key={u.id} className="p-2">{u.display_name} — {u.role}</li>
            ))}
          </ul>
        </div>
      )}

      {tab === "device" && (
        <div className="space-y-3">
          <div className="flex gap-2">
            <Button variant={theme === "dark" ? "primary" : "ghost"} onClick={() => saveTheme("dark")}>
              Dark
            </Button>
            <Button variant={theme === "light" ? "primary" : "ghost"} onClick={() => saveTheme("light")}>
              Light
            </Button>
          </div>
          <Button
            onClick={async () => {
              const buf = await exportCatalogBundle();
              const blob = new Blob([buf], { type: "application/json" });
              const url = URL.createObjectURL(blob);
              const a = document.createElement("a");
              a.href = url;
              a.download = "anyspace-catalog.json";
              a.click();
            }}
          >
            Export catalog
          </Button>
          <input
            type="file"
            accept="application/json"
            onChange={async (e) => {
              const file = e.target.files?.[0];
              if (!file) return;
              const buf = await file.arrayBuffer();
              await importCatalogBundle(buf);
              setNotice("Imported");
              refresh();
            }}
          />
        </div>
      )}
    </div>
  );
}
