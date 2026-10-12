import type { GridSize } from "@/wordsearch/grid";
import { Input } from "@/components/ui/input";
import { Field, FieldGroup, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";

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
    <FieldSet>
      <FieldLegend>Grid size</FieldLegend>
      <FieldGroup>
        <div className="grid grid-cols-2 gap-4">
          <Field>
            <FieldLabel htmlFor="grid-size-control-width-input">Width</FieldLabel>
            <Input
              id="grid-size-control-width-input"
              type="number"
              value={gridSize.width}
              onChange={(event) => updateWidth(event.target.valueAsNumber)}
            />
          </Field>
          <Field>
            <FieldLabel htmlFor="grid-size-control-height-input">Height</FieldLabel>
            <Input
              id="grid-size-control-height-input"
              type="number"
              value={gridSize.height}
              onChange={(event) => updateHeight(event.target.valueAsNumber)}
            />
          </Field>
        </div>
      </FieldGroup>
    </FieldSet>
  );
}
