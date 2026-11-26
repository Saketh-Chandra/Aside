export type SceneDirection = "right" | "left";

export type SceneAction =
  | { type: "appear"; direction: SceneDirection }
  | { type: "enter"; direction: SceneDirection; plays: number }
  | { type: "land" }
  | { type: "rest"; plays: number }
  | { type: "speak"; text: string; plays: number }
  | { type: "exit"; direction: SceneDirection; plays: number };

export type SceneCharacter = {
  appear: (direction: SceneDirection, signal: AbortSignal) => Promise<void>;
  enter: (
    direction: SceneDirection,
    plays: number,
    signal: AbortSignal,
  ) => Promise<void>;
  land: (signal: AbortSignal) => Promise<void>;
  rest: (plays: number, signal: AbortSignal) => Promise<void>;
  speak: (text: string, plays: number, signal: AbortSignal) => Promise<void>;
  exit: (
    direction: SceneDirection,
    plays: number,
    signal: AbortSignal,
  ) => Promise<void>;
};
