import {
  createContext,
  useContext,
  useEffect,
  useState,
  type ReactNode,
} from "react";

const AGENT_BASE = "http://127.0.0.1:9477";

export type AgentEventPayload = {
  type: string;
  profile_id?: string;
  state?: string;
  workspace?: string;
  path?: string;
  observed?: string;
  data?: unknown;
};

type Ctx = {
  lastEvent: AgentEventPayload | null;
  connectionState: string;
  syncProgress: string | null;
  setConnectionState: (s: string) => void;
};

const AgentEventsContext = createContext<Ctx | null>(null);

export function AgentEventsProvider({ children }: { children: ReactNode }) {
  const [lastEvent, setLastEvent] = useState<AgentEventPayload | null>(null);
  const [connectionState, setConnectionState] = useState("disconnected");
  const [syncProgress, setSyncProgress] = useState<string | null>(null);

  useEffect(() => {
    const source = new EventSource(`${AGENT_BASE}/events`);
    source.addEventListener("agent", (ev) => {
      try {
        const payload = JSON.parse(ev.data) as AgentEventPayload;
        setLastEvent(payload);
        if (
          (payload.type === "connection_state" ||
            payload.type === "ConnectionState") &&
          payload.state
        ) {
          setConnectionState(payload.state);
        }
        if (payload.type === "sync_progress" && payload.path) {
          setSyncProgress(payload.path);
        }
      } catch {
        /* ignore */
      }
    });
    return () => source.close();
  }, []);

  return (
    <AgentEventsContext.Provider
      value={{
        lastEvent,
        connectionState,
        syncProgress,
        setConnectionState,
      }}
    >
      {children}
    </AgentEventsContext.Provider>
  );
}

export function useAgentEventsContext() {
  const ctx = useContext(AgentEventsContext);
  if (!ctx) {
    throw new Error("AgentEventsProvider required");
  }
  return ctx;
}
