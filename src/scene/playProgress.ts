/** How far `plays` passes have gone, from 0 to 1. `loops` counts passes that already wrapped. */
export function clipPlayProgress(
  loops: number,
  timeSeconds: number,
  durationSeconds: number,
  plays: number,
): number {
  const total = durationSeconds * plays;
  if (!(total > 0)) {
    return 1;
  }

  const elapsed = Math.min(loops * durationSeconds + Math.max(timeSeconds, 0), total);
  return elapsed / total;
}
