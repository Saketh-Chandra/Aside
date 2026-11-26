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
        await character.enter(action.direction, action.plays, signal);
        break;
      case "land":
        await character.land(signal);
        break;
      case "rest":
        await character.rest(action.plays, signal);
        break;
      case "speak":
        await character.speak(action.text, action.plays, signal);
        break;
      case "exit":
        await character.exit(action.direction, action.plays, signal);
        break;
    }
  }
}
