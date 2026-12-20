import type { CharacterManifest, SceneDialogueKey } from "../character/manifest";
import { SCENE_DIALOGUE_KEYS } from "../character/manifest";

export const LINE_CATALOG_KEYS = [
  ...SCENE_DIALOGUE_KEYS,
  "personalReminder",
] as const;
export type LineCatalogKey = (typeof LINE_CATALOG_KEYS)[number];

export type DialogueLines = {
  lines: string[];
  longWork?: string[];
};

export type CatalogAddition = {
  key: LineCatalogKey;
  text: string;
  longWork: boolean;
};

export const LINE_CATALOG: Record<LineCatalogKey, DialogueLines> = {
  testAppearance: {
    lines: ["Just checking in.", "Looking in for a moment."],
  },
  workComplete: {
    lines: [
      "Work is done. Time for a break.",
      "That interval is finished. Take the break.",
    ],
    longWork: [
      "That was a long stretch. Take the break.",
      "Fifty minutes or more. Step away.",
    ],
  },
  breakComplete: {
    lines: [
      "Break's over. Back to it when you're ready.",
      "Break's finished.",
    ],
  },
  aside: {
    lines: ["Just a little aside.", "A short look, then I'll go."],
  },
  water: {
    lines: [
      "There's water if you want it.",
      "A glass of water, then I'll go.",
      "Pause for a sip. I'll wait.",
      "Water's there when you want it.",
      "I came by for a drink of water.",
      "A little water, then back to it.",
    ],
  },
  takeBreak: {
    lines: [
      "You've been at this a while. Step away.",
      "Stand up for a minute. I'll be here.",
      "That's a long stretch. Take a breath.",
      "Leave the desk for a moment.",
      "A short break still counts.",
      "Walk a little. The work will keep.",
    ],
  },
  personalReminder: {
    lines: [
      "Psst, one thing:",
      "A note you asked me to bring:",
      "You wanted a reminder:",
      "This one's from you:",
      "I have something of yours:",
      "You asked me to mention this:",
    ],
  },
};

export function dialogueLines(
  manifest: CharacterManifest,
  key: SceneDialogueKey,
): DialogueLines | null {
  const entry = manifest.dialogue[key];
  if (!entry) {
    return null;
  }
  if (typeof entry === "string") {
    return { lines: [entry] };
  }
  if (Array.isArray(entry)) {
    return { lines: entry };
  }
  return { lines: entry.lines, longWork: entry.longWork };
}

export function mergeCatalog(
  additions: readonly CatalogAddition[],
): Record<LineCatalogKey, DialogueLines> {
  const catalog = Object.fromEntries(
    LINE_CATALOG_KEYS.map((key) => [
      key,
      {
        lines: [...LINE_CATALOG[key].lines],
        longWork: LINE_CATALOG[key].longWork
          ? [...LINE_CATALOG[key].longWork]
          : undefined,
      },
    ]),
  ) as Record<LineCatalogKey, DialogueLines>;

  for (const addition of additions) {
    if (addition.longWork) {
      if (addition.key === "workComplete") {
        catalog.workComplete.longWork = [
          ...(catalog.workComplete.longWork ?? []),
          addition.text,
        ];
      }
      continue;
    }
    catalog[addition.key].lines.push(addition.text);
  }
  return catalog;
}

export function chooseLine(
  lines: readonly string[],
  avoid: string | null,
  random: () => number,
): string {
  const pool =
    lines.length > 1 && avoid !== null && lines.includes(avoid)
      ? lines.filter((line) => line !== avoid)
      : lines;
  const usable = pool.length > 0 ? pool : lines;
  const index = Math.min(
    usable.length - 1,
    Math.max(0, Math.floor(random() * usable.length)),
  );
  return usable[index] ?? "";
}

export function lineForVisit(
  manifest: CharacterManifest,
  key: LineCatalogKey,
  options: {
    longWork?: boolean;
    avoid?: string | null;
    random?: () => number;
    catalog?: Record<LineCatalogKey, DialogueLines>;
  } = {},
): string {
  const longWork = options.longWork ?? false;
  const random = options.random ?? (() => 0);
  const catalog = options.catalog ?? LINE_CATALOG;
  const own =
    key === "personalReminder" ? null : dialogueLines(manifest, key);
  const lines = own
    ? longWork && own.longWork && own.longWork.length > 0
      ? own.longWork
      : own.lines
    : longWork && catalog[key].longWork && catalog[key].longWork.length > 0
      ? catalog[key].longWork
      : catalog[key].lines;
  return chooseLine(lines, options.avoid ?? null, random);
}

export function personalReminderBubble(
  text: string,
  due: string,
  late: boolean,
): string {
  return late ? `${text} (due ${due})` : text;
}
