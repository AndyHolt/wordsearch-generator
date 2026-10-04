import type { GridSize } from "../wordsearch/grid";

export interface GridSizeControlProps {
  gridSize: GridSize;
  updateGridSize: (newSize: GridSize) => void;
}

export function GridSizeControl({ gridSize, updateGridSize }: GridSizeControlProps) {
  function updateWidth(width: number) {
    if (Number.isNaN(width)) return;

    updateGridSize({
      width: width,
      height: gridSize.height,
    });
  }

  function updateHeight(height: number) {
    if (Number.isNaN(height)) return;

    updateGridSize({
      width: gridSize.width,
      height: height,
    });
  }

  return (
    <>
      <div>Grid size:</div>
      <div>
        Width:{" "}
        <input
          type="number"
          value={gridSize.width}
          onChange={(event) => updateWidth(event.target.valueAsNumber)}
        />
      </div>
      <div>
        Height:{" "}
        <input
          type="number"
          value={gridSize.height}
          onChange={(event) => updateHeight(event.target.valueAsNumber)}
        />
      </div>
    </>
  );
}
