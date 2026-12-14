export default function JsonBlock({ data }: { data: unknown }) {
  const formatted = JSON.stringify(data, null, 2);
  return (
    <pre className="overflow-auto rounded bg-zinc-950 p-4 text-xs leading-relaxed text-zinc-300">
      <code>{formatted}</code>
    </pre>
  );
}
