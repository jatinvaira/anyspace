type Props = { title: string; hint?: string };

export function EmptyState({ title, hint }: Props) {
  return (
    <div className="rounded-lg border border-dashed border-slate-700 p-4 text-center">
      <p className="text-sm text-slate-300">{title}</p>
      {hint && <p className="mt-1 text-xs text-slate-500">{hint}</p>}
    </div>
  );
}
