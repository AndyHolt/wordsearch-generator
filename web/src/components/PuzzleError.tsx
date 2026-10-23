import type { ComponentPropsWithoutRef } from "react";
import { Alert, AlertDescription, AlertTitle } from "./ui/alert";
import { AlertTriangleIcon } from "lucide-react";
import { cn } from "@/lib/utils";

export interface PuzzleErrorProps extends ComponentPropsWithoutRef<typeof Alert> {
  error: string;
}

export function PuzzleError({ error, className, ...props }: PuzzleErrorProps) {
  return (
    <Alert className={cn("bg-blaze-200 text-blaze-700 border-blaze-700", className)} {...props}>
      <AlertTriangleIcon />
      <AlertTitle>Error</AlertTitle>
      <AlertDescription className="text-shadow-gray/70">{error}</AlertDescription>
    </Alert>
  );
}
