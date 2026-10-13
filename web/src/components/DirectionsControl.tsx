import { directionLabel, directions, type Direction } from "@/wordsearch/directions";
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
    <FieldSet>
      <FieldLegend className={cn(emptyDirections && "text-destructive")}>Directions</FieldLegend>
      {directions.map((direction) => (
        <Field orientation="horizontal" key={direction}>
          <Checkbox
            id={direction}
            checked={directionState(direction)}
            onCheckedChange={() => toggleDirection(direction)}
          />
          <FieldLabel htmlFor={direction}>{directionLabel[direction]}</FieldLabel>
        </Field>
      ))}
      {emptyDirections && <FieldError>At least one direction must be selected</FieldError>}
    </FieldSet>
  );
}
