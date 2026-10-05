import { useState } from "react";
import { WordList } from "@/components/WordList";
import { DEFAULT_GRID_SIZE, type GridSize } from "@/wordsearch/grid";
import { GridSizeControl } from "@/components/GridSizeControl";
import { DEFAULT_DIRECTIONS, toggleDirection, type Direction } from "@/wordsearch/directions";
import { DirectionsControl } from "@/components/DirectionsControl";
import { generateWordsearch, type Puzzle } from "@/wordsearch/wordsearch";
import { PuzzleDisplay } from "@/components/PuzzleDisplay";

export function WordSearchGenerator() {
  const [words, setWords] = useState<string[]>([]);
  const [gridSize, setGridSize] = useState<GridSize>(DEFAULT_GRID_SIZE);
  const [directions, setDirections] = useState<Direction[]>(DEFAULT_DIRECTIONS);
  const [puzzle, setPuzzle] = useState<Puzzle | null>(null);

  return (
    <>
      <section className="puzzle-controls screen-only">
        <WordList words={words} addWord={(word) => setWords((previous) => [...previous, word])} />
        <GridSizeControl
          gridSize={gridSize}
          updateGridSize={(newGridSize) => setGridSize(newGridSize)}
        />
        <DirectionsControl
          selectedDirections={directions}
          toggleDirection={(direction) => setDirections(toggleDirection(directions, direction))}
        />
        <button
          onClick={() =>
            setPuzzle(
              generateWordsearch({
                words,
                directions,
                width: gridSize.width,
                height: gridSize.height,
                seed: "42",
              }),
            )
          }
        >
          Generate
        </button>
        <button disabled={!puzzle} onClick={() => window.print()}>
          Print
        </button>
      </section>
      {puzzle && (
        <section className="puzzle-display">
          <PuzzleDisplay puzzle={puzzle} />{" "}
        </section>
      )}
    </>
  );
}
