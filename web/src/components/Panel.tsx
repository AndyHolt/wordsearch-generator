import type { ReactNode } from "react";

export interface PanelProps {
  children: ReactNode;
}

export function Panel({ children }: PanelProps) {
  return <div className="mb-4 py-4 px-6 rounded-lg border border-shadow-gray">{children}</div>;
}

export function HighlightPanel({ children }: PanelProps) {
  return (
    <div className="mb-4 py-4 px-6 rounded-lg border border-shadow-gray bg-card">{children}</div>
  );
}
