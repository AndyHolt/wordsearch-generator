import { formatDisplayCase, type DisplayCase, type WordListPosition } from "@/wordsearch/display";
import type { Puzzle } from "@/wordsearch/wordsearch";
import styles from "./PuzzleDisplay.module.css";
import { cn } from "@/lib/utils";

export interface PuzzleDisplayProps {
  puzzle: Puzzle;
  displayCase: DisplayCase;
  wordListPosition: WordListPosition;
  showAnswers: boolean;
}

export function PuzzleDisplay({
  puzzle,
  displayCase,
  wordListPosition,
  showAnswers,
}: PuzzleDisplayProps) {
  const longList = puzzle.words.length > puzzle.height;

  return (
    <div className={`${styles.layout} font-puzzle`} data-position={wordListPosition}>
      <div
        className={`${styles.grid} puzzle-grid grid`}
        style={{
          gridTemplateColumns: `repeat(${puzzle.width}, 1.5rem)`,
          gridAutoRows: "1.5rem",
        }}
      >
        {puzzle.cells.map((cell, idx) => (
          <div
            key={idx}
            className={cn(styles.cell, "grid place-items-center leading-none")}
            data-cell-kind={cell.kind}
            data-show-answers={showAnswers}
          >
            {formatDisplayCase(cell.letter, displayCase)}
          </div>
        ))}
      </div>
      <div
        className={`${styles.wordList} puzzle-words`}
        data-position={wordListPosition}
        data-length={longList}
      >
        {puzzle.words.map((word) => (
          <div key={word}>{word}</div>
        ))}
      </div>
    </div>
  );
}
