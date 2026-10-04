import type { SceneAction, SceneCharacter } from "./types";
import { throwIfAborted } from "./wait";

export async function runScene(
  actions: SceneAction[],
  character: SceneCharacter,
  signal: AbortSignal,
): Promise<void> {
  for (const action of actions) {
    throwIfAborted(signal);

    switch (action.type) {
      case "appear":
        await character.appear(action.direction, signal);
        break;
      case "enter":
        await character.enter(action.direction, action.durationMs, signal);
        break;
      case "speak":
        await character.speak(action.text, action.durationMs, signal);
        break;
      case "exit":
        await character.exit(action.direction, action.durationMs, signal);
        break;
    }
  }
}
