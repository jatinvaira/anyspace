import { useEffect, useMemo, useState } from "react";
import {
  deleteWorkspace,
  dispatch,
  fetchLayout,
  fetchSystemInfo,
  fetchWorkspaceConfig,
  saveLayout,
} from "./api/agent";
import { AgentGate } from "./components/AgentGate";
import { Onboarding } from "./components/Onboarding";
import { StatusBar } from "./components/StatusBar";
import { WorkspaceWizard } from "./components/WorkspaceWizard";
import { useAgentEvents } from "./hooks/useAgentEvents";
import { useWorkspaces } from "./hooks/useWorkspaces";
import { panelLabels, panelRegistry, type PanelId } from "./panels/registry";
import { Badge } from "./visual/Badge";
import { Button } from "./visual/Button";

type PanelState = {
  id: string;
  visible: boolean;
  order: number;
  width_fraction: number;
  height_fraction: number;
};

export default function App() {
  const { names, loading, refresh } = useWorkspaces();
  const [workspaceName, setWorkspaceName] = useState("");
  const [panels, setPanels] = useState<PanelState[]>([]);
  const { connectionState } = useAgentEvents();
  const [observed, setObserved] = useState<string | undefined>();
  const [wizardOpen, setWizardOpen] = useState(false);
  const [viewMode, setViewMode] = useState<"grid" | "focus">("grid");
  const [focusedPanel, setFocusedPanel] = useState<PanelId>("connection");
  const [sysOs, setSysOs] = useState<string>("");
  const [wsMeta, setWsMeta] = useState<{ kind?: string; template?: string }>({});
  const [confirmDelete, setConfirmDelete] = useState(false);

  useEffect(() => {
    fetchSystemInfo()
      .then((info) => setSysOs(`${info.os}/${info.arch}`))
      .catch(() => {});
  }, []);

  useEffect(() => {
    if (!workspaceName) return;
    fetchWorkspaceConfig(workspaceName)
      .then((cfg) => setWsMeta(cfg.runtime ?? {}))
      .catch(() => setWsMeta({}));
    const tick = async () => {
      try {
        const resp = await dispatch("workspace.status", { name: workspaceName });
        if (resp.observed) setObserved(resp.observed);
      } catch {
        // ignore transient poll error
      }
    };
    tick();
    const id = setInterval(tick, 5000);
    return () => clearInterval(id);
  }, [workspaceName]);

  useEffect(() => {
    if (!workspaceName && names.length > 0) {
      setWorkspaceName(names[0]);
    } else if (workspaceName && names.length > 0 && !names.includes(workspaceName)) {
      setWorkspaceName(names[0]);
    }
  }, [names, workspaceName]);

  useEffect(() => {
    fetchLayout().then((layout) => setPanels(layout.panels ?? []));
  }, []);

  const visiblePanels = useMemo(
    () =>
      [...panels]
        .filter((p) => p.visible)
        .sort((a, b) => a.order - b.order),
    [panels],
  );

  const togglePanel = (id: string) => {
    setPanels((prev) => {
      const next = prev.map((p) =>
        p.id === id ? { ...p, visible: !p.visible } : p,
      );
      saveLayout({ version: 1, panels: next });
      return next;
    });
  };

  const movePanel = (id: string, dir: -1 | 1) => {
    setPanels((prev) => {
      const sorted = [...prev].sort((a, b) => a.order - b.order);
      const idx = sorted.findIndex((p) => p.id === id);
      const swap = idx + dir;
      if (swap < 0 || swap >= sorted.length) return prev;
      const a = sorted[idx].order;
      sorted[idx].order = sorted[swap].order;
      sorted[swap].order = a;
      saveLayout({ version: 1, panels: sorted });
      return sorted;
    });
  };

  const handleCreated = async (createdName: string) => {
    await refresh();
    setWorkspaceName(createdName);
  };

  const handleDelete = async () => {
    if (!workspaceName) return;
    await deleteWorkspace(workspaceName);
    setConfirmDelete(false);
    setWorkspaceName("");
    await refresh();
  };

  return (
    <AgentGate>
      <div className="flex min-h-screen bg-surface text-slate-100">
        {/* Sidebar */}
        <aside className="hidden w-64 shrink-0 flex-col border-r border-slate-800/80 bg-panel/60 p-4 md:flex">
          <div className="mb-6 flex items-center justify-between">
            <div>
              <h1 className="text-lg font-semibold tracking-tight text-slate-100">
                Anyspace
              </h1>
              {sysOs && (
                <span className="text-[10px] uppercase tracking-wider text-slate-500">
                  {sysOs}
                </span>
              )}
            </div>
            <Badge tone="ok">local</Badge>
          </div>

          <div className="mb-5 space-y-2">
            <label className="block text-[11px] font-medium uppercase tracking-wider text-slate-500">
              Workspace
            </label>
            <select
              className="w-full rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-sm text-slate-100 focus:border-accent focus:outline-none"
              value={workspaceName}
              onChange={(e) => {
                setConfirmDelete(false);
                setWorkspaceName(e.target.value);
              }}
            >
              {names.length === 0 && <option value="">None</option>}
              {names.map((n) => (
                <option key={n} value={n}>
                  {n}
                </option>
              ))}
            </select>
            <div className="flex gap-2">
              <Button variant="primary" onClick={() => setWizardOpen(true)}>
                + New
              </Button>
              {workspaceName && !confirmDelete && (
                <Button onClick={() => setConfirmDelete(true)}>Delete</Button>
              )}
              {workspaceName && confirmDelete && (
                <Button variant="danger" onClick={handleDelete}>
                  Confirm
                </Button>
              )}
            </div>
          </div>

          {workspaceName && (
            <>
              <div className="mb-3 flex rounded-lg border border-slate-800 bg-slate-900/70 p-0.5 text-xs">
                <button
                  type="button"
                  onClick={() => setViewMode("grid")}
                  className={`flex-1 rounded-md py-1 transition ${
                    viewMode === "grid"
                      ? "bg-slate-800 text-slate-100"
                      : "text-slate-400 hover:text-slate-200"
                  }`}
                >
                  Grid
                </button>
                <button
                  type="button"
                  onClick={() => setViewMode("focus")}
                  className={`flex-1 rounded-md py-1 transition ${
                    viewMode === "focus"
                      ? "bg-slate-800 text-slate-100"
                      : "text-slate-400 hover:text-slate-200"
                  }`}
                >
                  Focused
                </button>
              </div>

              <nav className="flex-1 space-y-1 overflow-y-auto">
                {panels.map((p) => {
                  const id = p.id as PanelId;
                  const active =
                    viewMode === "focus" ? focusedPanel === id : p.visible;
                  return (
                    <div
                      key={p.id}
                      className={`flex items-center justify-between rounded-lg px-2.5 py-1.5 text-xs transition ${
                        active
                          ? "bg-accent/15 text-accent"
                          : "text-slate-400 hover:bg-slate-800/60 hover:text-slate-200"
                      }`}
                    >
                      <button
                        type="button"
                        className="flex-1 text-left font-medium"
                        onClick={() => {
                          if (viewMode === "focus") {
                            setFocusedPanel(id);
                          } else {
                            togglePanel(p.id);
                          }
                        }}
                      >
                        {panelLabels[id] ?? p.id}
                      </button>
                      {viewMode === "grid" && (
                        <span className="flex items-center gap-1 text-slate-600">
                          <button
                            type="button"
                            className="hover:text-slate-300"
                            onClick={() => movePanel(p.id, -1)}
                          >
                            ↑
                          </button>
                          <button
                            type="button"
                            className="hover:text-slate-300"
                            onClick={() => movePanel(p.id, 1)}
                          >
                            ↓
                          </button>
                        </span>
                      )}
                    </div>
                  );
                })}
              </nav>
            </>
          )}
        </aside>

        {/* Main Content */}
        <main className="flex-1 overflow-y-auto p-5 md:p-7">
          {/* Mobile header */}
          <header className="mb-5 flex flex-wrap items-center justify-between gap-3 md:hidden">
            <h1 className="text-xl font-semibold tracking-tight">Anyspace</h1>
            <div className="flex items-center gap-2">
              <select
                className="rounded-md border border-slate-700 bg-slate-900 px-2 py-1 text-sm"
                value={workspaceName}
                onChange={(e) => setWorkspaceName(e.target.value)}
              >
                {names.map((n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ))}
              </select>
              <Button variant="primary" onClick={() => setWizardOpen(true)}>
                + New
              </Button>
            </div>
          </header>

          {!loading && names.length === 0 && (
            <Onboarding onCreateClick={() => setWizardOpen(true)} />
          )}

          {workspaceName && (
            <>
              <StatusBar
                workspaceName={workspaceName}
                connectionState={connectionState}
                observed={observed}
                runtimeKind={wsMeta.kind}
                template={wsMeta.template}
              />

              {viewMode === "focus" ? (
                <div className="mx-auto max-w-4xl">
                  {(() => {
                    const Panel = panelRegistry[focusedPanel];
                    return Panel ? <Panel workspaceName={workspaceName} /> : null;
                  })()}
                </div>
              ) : (
                <div className="grid gap-4 lg:grid-cols-2">
                  {visiblePanels.map((p) => {
                    const Panel = panelRegistry[p.id as PanelId];
                    if (!Panel) return null;
                    return (
                      <div
                        key={p.id}
                        style={{
                          gridColumn:
                            p.width_fraction >= 1 ? "1 / -1" : undefined,
                        }}
                      >
                        <Panel workspaceName={workspaceName} />
                      </div>
                    );
                  })}
                </div>
              )}
            </>
          )}
        </main>
      </div>

      <WorkspaceWizard
        open={wizardOpen}
        onClose={() => setWizardOpen(false)}
        onCreated={handleCreated}
      />
    </AgentGate>
  );
}
