export type SceneDirection = "right" | "left";

export type SceneAction =
  | { type: "enter"; direction: SceneDirection; durationMs: number }
  | { type: "speak"; text: string; durationMs: number }
  | { type: "exit"; direction: SceneDirection; durationMs: number };

export type SceneCharacter = {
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
