import type { Puzzle } from "@/wordsearch/wordsearch";

export interface PuzzleDisplayProps {
  puzzle: Puzzle;
}

export function PuzzleDisplay({ puzzle }: PuzzleDisplayProps) {
  const rows = Array.from({ length: puzzle.height }, (_, i) => i);

  return (
    <div className="flex gap-8 justify-center">
      <div className="puzzle-grid">
        {rows.map((i) => (
          <pre key={i}>
            {puzzle.cells
              .slice(i * puzzle.width, (i + 1) * puzzle.width)
              .map((cell) => cell.letter)
              .join(" ")}
          </pre>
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
