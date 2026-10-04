import init, { generate } from "../generated/wordsearch/wordsearch_wasm";
import wasmUrl from "../generated/wordsearch/wordsearch_wasm_bg.wasm?url";
import type { Direction } from "./directions";

await init({ module_or_path: wasmUrl });

export interface WordsearchRequest {
  words: string[];
  directions: Direction[];
  width: number;
  height: number;
  seed: string;
}

export type CellKind = "word" | "filler";

export interface Cell {
  letter: string;
  kind: CellKind;
}

export interface Puzzle {
  words: string[];
  cells: Cell[];
  width: number;
  height: number;
  seed: string;
}

export function generateWordsearch(request: WordsearchRequest): Puzzle {
  let puzzle = generate(request);

  console.log(puzzle);

  return puzzle as Puzzle;
}
