import { formatDisplayCase, type DisplayCase } from "@/wordsearch/display";
import type { Puzzle } from "@/wordsearch/wordsearch";

export interface PuzzleDisplayProps {
  puzzle: Puzzle;
  displayCase: DisplayCase;
}

export function PuzzleDisplay({ puzzle, displayCase }: PuzzleDisplayProps) {
  return (
    <div className="flex gap-8 justify-center font-puzzle">
      <div
        className="puzzle-grid grid"
        style={{
          gridTemplateColumns: `repeat(${puzzle.width}, 1.5rem)`,
          gridAutoRows: "1.5rem",
        }}
      >
        {puzzle.cells.map((cell, idx) => (
          <div key={idx} className="grid place-items-center leading-none">
            {formatDisplayCase(cell.letter, displayCase)}
          </div>
        ))}
      </div>
      <div>
        {puzzle.words.map((word) => (
          <div key={word}>{word}</div>
        ))}
      </div>
    </div>
  );
}
