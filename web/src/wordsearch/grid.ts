export interface GridSize {
  width: number;
  height: number;
}

export const DEFAULT_GRID_SIZE = {
  width: 10,
  height: 10,
} as const satisfies GridSize;
