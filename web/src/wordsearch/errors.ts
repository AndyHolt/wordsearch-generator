export interface InvalidInputDimension {
  code: "invalid_input";
  field: "width" | "height";
  reason: "not_finite" | "not_whole" | "out_of_range";
}

export interface InvalidInputSeed {
  code: "invalid_input";
  field: "seed";
  reason: "invalid_integer";
}

export interface InvalidInputDirection {
  code: "invalid_input";
  field: "directions";
  reason: "unknown_direction";
}

export type InvalidInput = InvalidInputDimension | InvalidInputSeed | InvalidInputDirection;

export interface GridSizeZero {
  code: "grid_size_zero";
}

export interface GridSizeLimitExceeded {
  code: "grid_size_limit_exceeded";
}

export interface NoSolution {
  code: "no_solution";
}

export interface NoWords {
  code: "no_words";
}

export interface NoDirections {
  code: "no_directions";
}

export interface WordTooLong {
  code: "word_too_long";
  word: string;
}

export interface WordContainsNoUsableCharacters {
  code: "word_contains_no_usable_characters";
  word: string;
}

export interface DuplicateWord {
  code: "duplicate_word";
  word: string;
}

export interface UnknownError {
  code: "unknown";
  message: string;
}

export type ApiError =
  | InvalidInput
  | GridSizeZero
  | GridSizeLimitExceeded
  | NoSolution
  | NoWords
  | NoDirections
  | WordTooLong
  | WordContainsNoUsableCharacters
  | DuplicateWord
  | UnknownError;

export function convertError(wasmError: any): ApiError {
  const errorCode = wasmError.code;
  switch (errorCode) {
    case "invalid_input":
      return {
        code: errorCode,
        field: wasmError.field,
        reason: wasmError.reason,
      } as InvalidInput;
    case "grid_size_zero":
    case "grid_size_limit_exceeded":
    case "no_solution":
    case "no_words":
    case "no_directions":
      return { code: errorCode };
    case "word_too_long":
    case "word_contains_no_usable_characters":
    case "duplicate_word":
      return {
        code: errorCode,
        word: wasmError.word,
      };
    default:
      return {
        code: "unknown",
        message: String(wasmError),
      };
  }
}
