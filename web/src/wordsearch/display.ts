export type DisplayCase = "upper" | "lower";

export const DEFAULT_DISPLAY_CASE: DisplayCase = "lower";

export function formatDisplayCase(str: string, displayCase: DisplayCase): string {
  switch (displayCase) {
    case "upper":
      return str.toLocaleUpperCase();
    case "lower":
      return str.toLocaleLowerCase();
    default: {
      let exhaustive: never = displayCase;
      throw new Error(`unexpected display case: ${exhaustive}`);
    }
  }
}

export type WordListPosition = "above" | "below" | "left" | "right";

export const DEFAULT_WORD_LIST_POSITION: WordListPosition = "right";
