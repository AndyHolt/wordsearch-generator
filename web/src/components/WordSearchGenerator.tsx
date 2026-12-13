import { useState } from "react";
import { WordList } from "@/components/WordList";
import { DEFAULT_GRID_SIZE, isValidDimension, type GridSize } from "@/wordsearch/grid";
import { GridSizeControl } from "@/components/GridSizeControl";
import { DEFAULT_DIRECTIONS, toggleDirection, type Direction } from "@/wordsearch/directions";
import { DirectionsControl } from "@/components/DirectionsControl";
import { generateWordsearch, type Puzzle } from "@/wordsearch/wordsearch";
import { PuzzleDisplay } from "@/components/PuzzleDisplay";
import { Button } from "@/components/ui/button";
import {
  DEFAULT_DISPLAY_CASE,
  DEFAULT_WORD_LIST_POSITION,
  type DisplayCase,
  type WordListPosition,
} from "@/wordsearch/display";
import { DisplayControls } from "@/components/DisplayControls";
import { HighlightPanel, Panel } from "@/components/Panel";
import { randomSeed } from "@/wordsearch/seed";
import { PuzzleError } from "./PuzzleError";
import { convertError, type ApiError } from "@/wordsearch/errors";

export function WordSearchGenerator() {
  const [words, setWords] = useState<string[]>([]);
  const [gridSize, setGridSize] = useState<GridSize>(DEFAULT_GRID_SIZE);
  const [directions, setDirections] = useState<Direction[]>(DEFAULT_DIRECTIONS);
  const [puzzle, setPuzzle] = useState<Puzzle | null>(null);
  const [puzzleError, setPuzzleError] = useState<ApiError | null>(null);
  const [displayCase, setDisplayCase] = useState<DisplayCase>(DEFAULT_DISPLAY_CASE);
  const [wordListPosition, setWordListPosition] = useState<WordListPosition>(
    DEFAULT_WORD_LIST_POSITION,
  );
  const [showAnswers, setShowAnswers] = useState<boolean>(false);

  const canGenerate =
    words.length > 0 &&
    isValidDimension(gridSize.width) &&
    isValidDimension(gridSize.height) &&
    directions.length > 0;

  const generateButtonText = puzzle ? "Regenerate" : "Generate";

  function generatePuzzle() {
    try {
      setPuzzle(
        generateWordsearch({
          words,
          directions,
          width: gridSize.width,
          height: gridSize.height,
          seed: randomSeed(),
        }),
      );
      setPuzzleError(null);
    } catch (err) {
      console.error(err);
      setPuzzle(null);
      setPuzzleError(convertError(err));
    }
  }

  return (
    <>
      <section className="puzzle-controls screen-only px-4 mb-4 min-w-[300px]">
        <div className="flex flex-col lg:flex-row items-center lg:justify-center lg:items-start gap-x-8 gap-y-6">
          <div className="w-full max-w-md">
            <HighlightPanel>
              <WordList words={words} setWords={setWords} />
            </HighlightPanel>
          </div>
          <div className="w-full max-w-md">
            <Panel>
              <GridSizeControl
                gridSize={gridSize}
                updateGridSize={(newGridSize) => setGridSize(newGridSize)}
              />
              <DirectionsControl
                selectedDirections={directions}
                toggleDirection={(direction) =>
                  setDirections(toggleDirection(directions, direction))
                }
              />
              <DisplayControls
                displayCase={displayCase}
                setDisplayCase={setDisplayCase}
                wordListPosition={wordListPosition}
                setWordListPosition={setWordListPosition}
                showAnswers={showAnswers}
                setShowAnswers={setShowAnswers}
              />
            </Panel>
            <div className="flex gap-x-2 justify-center mt-4">
              <Button disabled={!canGenerate} onClick={() => generatePuzzle()}>
                {generateButtonText}
              </Button>
              <Button disabled={!puzzle} onClick={() => window.print()}>
                Print
              </Button>
            </div>
          </div>
        </div>
      </section>
      {puzzle && (
        <section className="puzzle-display px-4 my-8">
          <PuzzleDisplay
            puzzle={puzzle}
            displayCase={displayCase}
            wordListPosition={wordListPosition}
            showAnswers={showAnswers}
          />
        </section>
      )}
      {puzzleError && (
        <section className="px-4 my-8 flex justify-center">
          <PuzzleError error={puzzleError} className="w-md" />
        </section>
      )}
    </>
  );
}
