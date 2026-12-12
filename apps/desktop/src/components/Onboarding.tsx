import { Button } from "../visual/Button";
import { EmptyState } from "../visual/EmptyState";

type Props = {
  onCreateClick?: () => void;
};

export function Onboarding({ onCreateClick }: Props) {
  return (
    <div className="mx-auto mt-10 max-w-xl rounded-2xl border border-slate-800 bg-panel/80 p-8 shadow-xl">
      <EmptyState
        title="Welcome to Anyspace"
        hint="Connect any local project—Docker Compose, Node.js, Python, Rust, Go, or static files—to your own Linux server over SSH."
      />
      {onCreateClick && (
        <div className="mt-6 flex justify-center">
          <Button variant="primary" onClick={onCreateClick}>
            + Create Workspace
          </Button>
        </div>
      )}
      <ol className="mt-6 list-decimal space-y-2 border-t border-slate-800/80 pt-5 pl-5 text-sm text-slate-400">
        <li>Click <strong>+ Create Workspace</strong> and pick your local project folder to auto-detect its runtime.</li>
        <li>Install <code className="text-slate-300">anyspace-runner</code> on your Linux host (<code className="text-slate-300">scripts/install-runner.sh</code>).</li>
        <li>Open <strong>Diagnostics</strong> to verify SSH, host keys, and runner connectivity.</li>
        <li>Click <strong>Connect</strong>, sync files, and start your project from Windows or Linux.</li>
      </ol>
    </div>
  );
}
