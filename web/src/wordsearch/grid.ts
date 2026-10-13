export interface GridSize {
  width: number;
  height: number;
}

export const DEFAULT_GRID_SIZE = {
  width: 10,
  height: 10,
} as const satisfies GridSize;

export const MAX_GRID_DIMENSION = 256;

export function isValidDimension(value: number): boolean {
  if (!Number.isFinite(value)) {
    return false;
  }
  if (value < 1) {
    return false;
  }
  if (value > MAX_GRID_DIMENSION) {
    return false;
  }
  return true;
}
