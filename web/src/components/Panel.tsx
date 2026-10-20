import type { ComponentPropsWithoutRef } from "react";
import { cn } from "@/lib/utils";

export type PanelProps = ComponentPropsWithoutRef<"div">;

export function Panel({ children, className, ...props }: PanelProps) {
  return (
    <div
      className={cn("mb-4 py-4 px-6 rounded-lg border border-shadow-gray", className)}
      {...props}
    >
      {children}
    </div>
  );
}

export function HighlightPanel({ children, className, ...props }: PanelProps) {
  return (
    <Panel className={cn("bg-card", className)} {...props}>
      {children}
    </Panel>
  );
}
