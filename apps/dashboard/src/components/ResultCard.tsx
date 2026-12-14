interface ResultCardProps {
  title: string;
  children: React.ReactNode;
  className?: string;
}

export default function ResultCard({ title, children, className = '' }: ResultCardProps) {
  return (
    <div className={`rounded-lg border border-zinc-700/50 bg-zinc-800/50 ${className}`}>
      <div className="border-b border-zinc-700/50 px-4 py-3">
        <h3 className="text-sm font-semibold uppercase tracking-wider text-zinc-400">{title}</h3>
      </div>
      <div className="p-4">{children}</div>
    </div>
  );
}
