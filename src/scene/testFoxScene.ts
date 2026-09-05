import type { CharacterManifest } from "../character/manifest";
import type { SceneAction } from "./types";

export function testFoxScene(manifest: CharacterManifest): SceneAction[] {
  return [
    { type: "enter", direction: "right", durationMs: 1_200 },
    {
      type: "speak",
      text: manifest.dialogue.testAppearance,
      durationMs: 2_200,
    },
    { type: "exit", direction: "right", durationMs: 1_000 },
  ];
}
