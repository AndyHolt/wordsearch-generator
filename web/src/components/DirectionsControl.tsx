import { directionLabel, directions, type Direction } from "../wordsearch/directions";

export interface DirectionsControlProps {
  selectedDirections: Direction[];
  toggleDirection: (direction: Direction) => void;
}

export function DirectionsControl({ selectedDirections, toggleDirection }: DirectionsControlProps) {
  function directionState(direction: Direction) {
    return selectedDirections.includes(direction);
  }

  return (
    <>
      <div>Directions:</div>
      {directions.map((direction, idx) => (
        <DirectionCheckbox
          key={idx}
          direction={direction}
          state={directionState(direction)}
          toggle={toggleDirection}
        />
      ))}
    </>
  );
}

interface DirectionCheckboxProps {
  direction: Direction;
  state: boolean;
  toggle: (direction: Direction) => void;
}

function DirectionCheckbox({ direction, state, toggle }: DirectionCheckboxProps) {
  return (
    <div>
      <input type="checkbox" checked={state} onChange={() => toggle(direction)} id={direction} />
      <label htmlFor={direction}>{directionLabel[direction]}</label>
    </div>
  );
}
