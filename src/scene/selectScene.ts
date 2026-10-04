import type { Stage } from "../appearance/events";
import {
  selectVisitVariant,
  type CharacterManifest,
  type SceneDialogueKey,
  type VisitVariant,
} from "../character/manifest";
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
  const variant = selectVisitVariant(manifest.visit);
  if (trigger === "pomodoro.work_completed") {
    return visit(lineFor(manifest, "workComplete"), direction, variant);
  }
  if (trigger === "pomodoro.break_completed") {
    return visit(lineFor(manifest, "breakComplete"), direction, variant);
  }
  if (trigger === "random.appearance") {
    return visit(lineFor(manifest, "aside"), direction, variant);
  }
  return visit(lineFor(manifest, "testAppearance"), direction, variant);
}

export function lineFor(
  manifest: CharacterManifest,
  key: SceneDialogueKey,
): string {
  return manifest.dialogue[key] ?? SCENE_DIALOGUE[key];
}

function visit(
  text: string,
  direction: SceneDirection,
  variant: VisitVariant,
): SceneAction[] {
  const speak: SceneAction = { type: "speak", text, durationMs: 2_200 };
  if (variant === "in-place") {
    return [{ type: "appear", direction }, speak];
  }

  return [
    { type: "enter", direction, durationMs: 1_200 },
    speak,
    { type: "exit", direction, durationMs: 1_000 },
  ];
}
