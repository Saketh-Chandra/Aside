import type { Stage } from "../appearance/events";
import type { CharacterManifest, SceneDialogueKey } from "../character/manifest";
import { sceneDirectionFromStage } from "./stage";
import type { SceneAction, SceneDirection } from "./types";

export const SCENE_DIALOGUE = {
  testAppearance: "Just checking in.",
  workComplete: "Work is done. Time for a break.",
  breakComplete: "Break's over. Back to it when you're ready.",
  aside: "Just a little aside.",
} as const satisfies Record<SceneDialogueKey, string>;

export function sceneFor(
  trigger: string,
  manifest: CharacterManifest,
  stage: Stage,
): SceneAction[] {
  const direction = sceneDirectionFromStage(stage);
  if (trigger === "pomodoro.work_completed") {
    return visit(lineFor(manifest, "workComplete"), direction);
  }
  if (trigger === "pomodoro.break_completed") {
    return visit(lineFor(manifest, "breakComplete"), direction);
  }
  if (trigger === "random.appearance") {
    return visit(lineFor(manifest, "aside"), direction);
  }
  return visit(lineFor(manifest, "testAppearance"), direction);
}

export function lineFor(
  manifest: CharacterManifest,
  key: SceneDialogueKey,
): string {
  return manifest.dialogue[key] ?? SCENE_DIALOGUE[key];
}

function visit(text: string, direction: SceneDirection): SceneAction[] {
  return [
    { type: "enter", direction, durationMs: 1_200 },
    { type: "speak", text, durationMs: 2_200 },
    { type: "exit", direction, durationMs: 1_000 },
  ];
}
