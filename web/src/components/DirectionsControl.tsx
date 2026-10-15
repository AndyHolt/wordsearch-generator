import { directionIcon, directionLabel, directions, type Direction } from "@/wordsearch/directions";
import { Field, FieldError, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Checkbox } from "@/components/ui/checkbox";
import { cn } from "@/lib/utils";

export interface DirectionsControlProps {
  selectedDirections: Direction[];
  toggleDirection: (direction: Direction) => void;
}

export function DirectionsControl({ selectedDirections, toggleDirection }: DirectionsControlProps) {
  function directionState(direction: Direction) {
    return selectedDirections.includes(direction);
  }

  const emptyDirections = selectedDirections.length == 0;

  return (
    <FieldSet className="mb-4 gap-y-2">
      <FieldLegend className={cn(emptyDirections && "text-destructive")}>Directions</FieldLegend>
      <div className="grid grid-flow-col grid-rows-4 gap-x-4 gap-y-1 justify-around">
        {directions.map((direction) => {
          const Icon = directionIcon[direction];
          return (
            <Field orientation="horizontal" key={direction}>
              <Checkbox
                id={direction}
                checked={directionState(direction)}
                onCheckedChange={() => toggleDirection(direction)}
              />
              <FieldLabel htmlFor={direction}>
                {directionLabel[direction]}
                <Icon className="size-4" />
              </FieldLabel>
            </Field>
          );
        })}
      </div>
      {emptyDirections && <FieldError>At least one direction must be selected</FieldError>}
    </FieldSet>
  );
}
