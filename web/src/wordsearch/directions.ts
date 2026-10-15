import {
  MoveDown,
  MoveDownLeft,
  MoveDownRight,
  MoveLeft,
  MoveRight,
  MoveUp,
  MoveUpLeft,
  MoveUpRight,
  type LucideIcon,
} from "lucide-react";

export const directions = [
  "right",
  "left",
  "up",
  "down",
  "right-up",
  "right-down",
  "left-up",
  "left-down",
] as const;

export type Direction = (typeof directions)[number];

export const directionLabel: Record<Direction, string> = {
  right: "Right",
  left: "Left",
  up: "Up",
  down: "Down",
  "right-up": "Right Up",
  "right-down": "Right Down",
  "left-up": "Left Up",
  "left-down": "Left Down",
};

export const directionIcon: Record<Direction, LucideIcon> = {
  right: MoveRight,
  left: MoveLeft,
  up: MoveUp,
  down: MoveDown,
  "right-up": MoveUpRight,
  "right-down": MoveDownRight,
  "left-up": MoveUpLeft,
  "left-down": MoveDownLeft,
};

export const DEFAULT_DIRECTIONS: Direction[] = ["right", "down"];

export function toggleDirection(initial: Direction[], toggled: Direction): Direction[] {
  if (initial.includes(toggled)) {
    return initial.filter((dir) => dir !== toggled);
  }
  return [...initial, toggled];
}
