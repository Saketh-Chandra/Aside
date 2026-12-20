import type { Stage } from "../appearance/events";
import {
  playCounts,
  selectVisitVariant,
  type CharacterManifest,
  type PlayCounts,
  type VisitVariant,
} from "../character/manifest";
import {
  LINE_CATALOG,
  lineForVisit,
  type CatalogAddition,
  type DialogueLines,
  type LineCatalogKey,
} from "./lines";
import { sceneDirectionFromStage } from "./stage";
import type { SceneAction, SceneDirection } from "./types";

export const SCENE_DIALOGUE = {
  testAppearance: LINE_CATALOG.testAppearance.lines[0],
  workComplete: LINE_CATALOG.workComplete.lines[0],
  breakComplete: LINE_CATALOG.breakComplete.lines[0],
  aside: LINE_CATALOG.aside.lines[0],
  water: LINE_CATALOG.water.lines[0],
  takeBreak: LINE_CATALOG.takeBreak.lines[0],
  personalReminder: LINE_CATALOG.personalReminder.lines[0],
} as const satisfies Record<LineCatalogKey, string>;

export type LineChoice = {
  longWork?: boolean;
  avoid?: string | null;
  random?: () => number;
  catalog?: Record<LineCatalogKey, DialogueLines>;
  additions?: readonly CatalogAddition[];
};

export function dialogueKeyFor(trigger: string): LineCatalogKey {
  if (trigger === "pomodoro.work_completed") {
    return "workComplete";
  }
  if (trigger === "pomodoro.break_completed") {
    return "breakComplete";
  }
  if (trigger === "random.appearance") {
    return "aside";
  }
  if (trigger === "reminder.water") {
    return "water";
  }
  if (trigger === "reminder.take_break") {
    return "takeBreak";
  }
  if (trigger === "reminder.personal") {
    return "personalReminder";
  }
  return "testAppearance";
}

export function sceneFor(
  trigger: string,
  manifest: CharacterManifest,
  stage: Stage,
  options: LineChoice = {},
): SceneAction[] {
  const direction = sceneDirectionFromStage(stage);
  const variant = selectVisitVariant(manifest.visit);
  return visit(
    lineFor(manifest, dialogueKeyFor(trigger), options),
    direction,
    variant,
    playCounts(manifest),
  );
}

export function lineFor(
  manifest: CharacterManifest,
  key: LineCatalogKey,
  options: LineChoice = {},
): string {
  return lineForVisit(manifest, key, options);
}

function visit(
  text: string,
  direction: SceneDirection,
  variant: VisitVariant,
  counts: PlayCounts,
): SceneAction[] {
  const speak: SceneAction = { type: "speak", text, plays: counts.talk };
  const beforeLine: SceneAction[] =
    counts.idle === undefined
      ? [{ type: "land" }]
      : [{ type: "rest", plays: counts.idle }];
  if (variant === "in-place") {
    return [{ type: "appear", direction }, ...beforeLine, speak];
  }

  return [
    { type: "enter", direction, plays: counts.entrance },
    ...beforeLine,
    speak,
    { type: "exit", direction, plays: counts.entrance },
  ];
}
