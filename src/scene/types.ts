export type SceneDirection = "right" | "left";

export type SceneAction =
  | { type: "appear"; direction: SceneDirection }
  | { type: "enter"; direction: SceneDirection; durationMs: number }
  | { type: "speak"; text: string; durationMs: number }
  | { type: "exit"; direction: SceneDirection; durationMs: number };

export type SceneCharacter = {
  appear: (direction: SceneDirection, signal: AbortSignal) => Promise<void>;
  enter: (
    direction: SceneDirection,
    durationMs: number,
    signal: AbortSignal,
  ) => Promise<void>;
  speak: (
    text: string,
    durationMs: number,
    signal: AbortSignal,
  ) => Promise<void>;
  exit: (
    direction: SceneDirection,
    durationMs: number,
    signal: AbortSignal,
  ) => Promise<void>;
};
