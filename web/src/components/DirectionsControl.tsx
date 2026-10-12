import { directionLabel, directions, type Direction } from "@/wordsearch/directions";
import { Field, FieldLabel, FieldLegend, FieldSet } from "@/components/ui/field";
import { Checkbox } from "./ui/checkbox";

export interface DirectionsControlProps {
  selectedDirections: Direction[];
  toggleDirection: (direction: Direction) => void;
}

export function DirectionsControl({ selectedDirections, toggleDirection }: DirectionsControlProps) {
  function directionState(direction: Direction) {
    return selectedDirections.includes(direction);
  }

  return (
    <FieldSet>
      <FieldLegend>Directions</FieldLegend>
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
    </FieldSet>
  );
}
