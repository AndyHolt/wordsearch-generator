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

export const directionLabel: Record<Direction, String> = {
  "right": "Right",
  "left": "Left",
  "up": "Up",
  "down": "Down",
  "right-up": "Right Up",
  "right-down": "Right Down",
  "left-up": "Left Up",
  "left-down": "Left Down",
};

export const DEFAULT_DIRECTIONS: Direction[] = [
  "right",
  "down",
];

export function toggleDirection(initial: Direction[], toggled: Direction): Direction[] {
  if (initial.includes(toggled)) {
    return initial.filter(dir => dir !== toggled);
  }
  return [ ...initial, toggled ];
}
