import type { ComponentPropsWithoutRef } from "react";
import { Alert, AlertDescription, AlertTitle } from "./ui/alert";
import { AlertTriangleIcon } from "lucide-react";
import { cn } from "@/lib/utils";
import type { ApiError } from "@/wordsearch/errors";
import { MAX_GRID_DIMENSION } from "@/wordsearch/grid";

export interface PuzzleErrorProps extends ComponentPropsWithoutRef<typeof Alert> {
  error: ApiError;
}

export function PuzzleError({ error, className, ...props }: PuzzleErrorProps) {
  return (
    <Alert className={cn("bg-blaze-200 text-blaze-700 border-blaze-700", className)} {...props}>
      <AlertTriangleIcon />
      <AlertTitle>Error</AlertTitle>
      <AlertDescription className="text-shadow-Gray/70">{errorMessage(error)}</AlertDescription>
    </Alert>
  );
}

function errorMessage(err: ApiError): string {
  switch (err.code) {
    case "invalid_input": {
      switch (err.field) {
        case "width":
        case "height": {
          switch (err.reason) {
            case "not_finite":
              return `Grid ${err.field} must be finite.`;
            case "not_whole":
              return `Grid ${err.field} must be a whole number.`;
            case "out_of_range":
              return `Grid ${err.field} must be between 0 and ${MAX_GRID_DIMENSION}`;
          }
        }
        case "seed":
          return 'Received invalid random seed. Please click "Generate" to try again.';
        case "directions":
          return "Unexpected direction value. Please check directions and try again.";
      }
    }
    case "grid_size_zero":
      return "Grid width and height must be > 0. Please set to a higher value and try again.";
    case "grid_size_limit_exceeded":
      return `Grid width and height must be <= ${MAX_GRID_DIMENSION}. Please reduce size and try again.`;
    case "no_solution":
      return "Puzzle could not be created. Add more directions or increase grid size or reduce number of words and try again.";
    case "no_words":
      return "No words available. Ensure words have been added before generating.";
    case "no_directions":
      return "No directions available. Select directions for words and try again.";
    case "word_too_long":
      return `Word "${err.word}" is too long to fit in the grid. Increase grid size and try again.`;
    case "word_contains_no_usable_characters":
      return `Word "${err.word}" contains no usable characters. Please remove and try again.`;
    case "duplicate_word":
      return `Word "${err.word}" is a duplicate (after normalisation). Please update words and try again.`;
    case "unknown":
      return `Unexpected error. Please try again.`;
    default: {
      const exhaustive: never = err;
      throw new Error(`Unexpected error: ${exhaustive}`);
    }
  }
}
