import { useCallback, useEffect, useState } from "react";
import { fetchWorkspaces } from "../api/agent";

export function useWorkspaces() {
  const [names, setNames] = useState<string[]>([]);
  const [loading, setLoading] = useState(true);

  const refresh = useCallback(async () => {
    setLoading(true);
    try {
      const data = await fetchWorkspaces();
      setNames(data.workspaces ?? []);
    } catch {
      setNames([]);
    }
    setLoading(false);
  }, []);

  useEffect(() => {
    refresh();
  }, [refresh]);

  return { names, loading, refresh };
}
