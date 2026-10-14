import { useEffect, useMemo, useState } from "react";
import { dispatch, fetchLayout, saveLayout } from "./api/agent";
import { AgentGate } from "./components/AgentGate";
import { Onboarding } from "./components/Onboarding";
import { StatusBar } from "./components/StatusBar";
import { useAgentEvents } from "./hooks/useAgentEvents";
import { useWorkspaces } from "./hooks/useWorkspaces";
import { panelLabels, panelRegistry, type PanelId } from "./panels/registry";

type PanelState = {
  id: string;
  visible: boolean;
  order: number;
  width_fraction: number;
  height_fraction: number;
};

export default function App() {
  const { names, loading } = useWorkspaces();
  const [workspaceName, setWorkspaceName] = useState("");
  const [panels, setPanels] = useState<PanelState[]>([]);
  const { connectionState } = useAgentEvents();
  const [observed, setObserved] = useState<string | undefined>();

  useEffect(() => {
    if (!workspaceName) return;
    const tick = async () => {
      const resp = await dispatch("workspace.status", { name: workspaceName });
      if (resp.observed) setObserved(resp.observed);
    };
    tick();
    const id = setInterval(tick, 5000);
    return () => clearInterval(id);
  }, [workspaceName]);

  useEffect(() => {
    if (!workspaceName && names.length > 0) {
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

  return (
    <AgentGate>
      <div className="min-h-screen p-6">
        <header className="mb-6 flex flex-wrap items-center justify-between gap-4">
          <h1 className="text-2xl font-semibold tracking-tight">Anyspace</h1>
          <div className="flex flex-wrap items-center gap-2">
            <select
              className="rounded-md border border-slate-600 bg-slate-900 px-2 py-1 text-sm"
              value={workspaceName}
              onChange={(e) => setWorkspaceName(e.target.value)}
            >
              {names.map((n) => (
                <option key={n} value={n}>{n}</option>
              ))}
            </select>
          </div>
        </header>

        {!loading && names.length === 0 && <Onboarding />}

        {workspaceName && (
          <>
            <StatusBar
              workspaceName={workspaceName}
              connectionState={connectionState}
              observed={observed}
            />
            <div className="mb-4 flex flex-wrap gap-2">
              {panels.map((p) => (
                <span key={p.id} className="flex items-center gap-1">
                  <button
                    type="button"
                    className={`rounded-full px-3 py-1 text-xs ${
                      p.visible
                        ? "bg-accent/20 text-accent"
                        : "border border-slate-600 text-slate-400"
                    }`}
                    onClick={() => togglePanel(p.id)}
                  >
                    {panelLabels[p.id as PanelId] ?? p.id}
                  </button>
                  <button
                    type="button"
                    className="text-xs text-slate-600"
                    onClick={() => movePanel(p.id, -1)}
                  >
                    ↑
                  </button>
                  <button
                    type="button"
                    className="text-xs text-slate-600"
                    onClick={() => movePanel(p.id, 1)}
                  >
                    ↓
                  </button>
                </span>
              ))}
            </div>
            <div className="grid gap-4 md:grid-cols-2">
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
          </>
        )}
      </div>
    </AgentGate>
  );
}
