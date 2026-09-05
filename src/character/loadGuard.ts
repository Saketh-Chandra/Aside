export class LoadGeneration {
  private generation = 0;

  next(): number {
    this.generation += 1;
    return this.generation;
  }

  cancel(): void {
    this.generation += 1;
  }

  isCurrent(generation: number): boolean {
    return this.generation === generation;
  }
}

export function takeIfCurrent<T>(
  value: T,
  generation: number,
  guard: LoadGeneration,
  dispose: (value: T) => void,
): T {
  if (!guard.isCurrent(generation)) {
    dispose(value);
    throw new Error("Appearance was cancelled while loading.");
  }

  return value;
}
