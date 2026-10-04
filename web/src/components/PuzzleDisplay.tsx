import type { Puzzle } from "../wordsearch/wordsearch";

export interface PuzzleDisplayProps {
  puzzle: Puzzle;
}

export function PuzzleDisplay({ puzzle }: PuzzleDisplayProps) {
  const rows = Array.from({ length: puzzle.height }, (_, i) => i);

  return (
    <div>
      {rows.map(i => <pre>{puzzle.cells.slice(i * puzzle.width, (i+1) * puzzle.width).map(cell => cell.letter).join(" ")}</pre>)}
    </div>
  )
}
