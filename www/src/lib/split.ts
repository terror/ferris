export const DEFAULT_SPLIT = 50;

export const MAX_SPLIT = 80;

export const MIN_SPLIT = 20;

export function parseSplit(value: unknown): number {
  if (typeof value !== 'number' || !Number.isFinite(value)) {
    return DEFAULT_SPLIT;
  }

  return Math.min(
    MAX_SPLIT,
    Math.max(MIN_SPLIT, Math.round(value * 100) / 100)
  );
}
