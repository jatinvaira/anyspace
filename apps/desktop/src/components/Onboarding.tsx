import { EmptyState } from "../visual/EmptyState";

export function Onboarding() {
  return (
    <div className="mx-auto max-w-lg space-y-4">
      <EmptyState
        title="No workspaces yet"
        hint="Copy examples/invoxbill.workspace.yaml to ~/.anyspace/workspaces/<name>.yaml"
      />
      <ol className="list-decimal space-y-2 pl-5 text-sm text-slate-400">
        <li>Install the runner on your Linux host (scripts/install-runner.sh).</li>
        <li>Edit connection, source path, and ports in the YAML file.</li>
        <li>Use <strong>Resources &amp; platform</strong> to add storages, hosts, and credentials.</li>
        <li>Open Diagnostics and run preflight checks.</li>
        <li>Connect and trust the host key once.</li>
      </ol>
    </div>
  );
}
