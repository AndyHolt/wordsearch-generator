import type { GridSize } from "@/wordsearch/grid";
import { Input } from "@/components/ui/input";
import {
  Field,
  FieldError,
  FieldGroup,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field";

const MAX_GRID_DIMENSION = 256;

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

  const widthInvalid = gridSize.width < 1 || gridSize.width > MAX_GRID_DIMENSION;
  const heightInvalid = gridSize.height < 1 || gridSize.height > MAX_GRID_DIMENSION;

  return (
    <FieldSet>
      <FieldLegend>Grid size</FieldLegend>
      <FieldGroup>
        <div className="grid grid-cols-2 gap-4">
          <Field data-invalid={widthInvalid}>
            <FieldLabel htmlFor="grid-size-control-width-input">Width</FieldLabel>
            <Input
              id="grid-size-control-width-input"
              type="number"
              value={gridSize.width}
              onChange={(event) => updateWidth(event.target.valueAsNumber)}
              min="1"
              max={MAX_GRID_DIMENSION}
              aria-invalid={widthInvalid}
            />
            {widthInvalid && (
              <FieldError>Width must be between 1 and {MAX_GRID_DIMENSION}</FieldError>
            )}
          </Field>
          <Field data-invalid={heightInvalid}>
            <FieldLabel htmlFor="grid-size-control-height-input">Height</FieldLabel>
            <Input
              id="grid-size-control-height-input"
              type="number"
              value={gridSize.height}
              onChange={(event) => updateHeight(event.target.valueAsNumber)}
              min="1"
              max={MAX_GRID_DIMENSION}
              aria-invalid={heightInvalid}
            />
            {heightInvalid && (
              <FieldError>Height must be between 1 and {MAX_GRID_DIMENSION}</FieldError>
            )}
          </Field>
        </div>
      </FieldGroup>
    </FieldSet>
  );
}
