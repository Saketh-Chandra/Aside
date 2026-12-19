import { z } from "zod";

export const PACKAGE_FORMAT = 1;
export const PACKAGE_FORMAT_LISTS = 2;
export const PACKAGE_FORMAT_PLAYS = 3;
export const PACKAGE_FORMAT_REMINDERS = 4;

export const ACTION_NAMES = ["idle", "walk", "talk"] as const;
export type ActionName = (typeof ACTION_NAMES)[number];

export const VISIT_VARIANTS = ["walk-on", "in-place"] as const;
export type VisitVariant = (typeof VISIT_VARIANTS)[number];

export const SCENE_DIALOGUE_KEYS = [
  "testAppearance",
  "workComplete",
  "breakComplete",
  "aside",
  "water",
  "takeBreak",
] as const;
export type SceneDialogueKey = (typeof SCENE_DIALOGUE_KEYS)[number];

const PACKAGE_ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const SEMVER =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$/;

const sentence = z.string().min(1);
const lineList = z.array(sentence).min(1);
const taggedLines = z
  .object({
    lines: lineList,
    longWork: lineList.optional(),
  })
  .strict();
const dialogueEntry = z.union([sentence, lineList, taggedLines]);

const dialogueSchema = z
  .object({
    testAppearance: dialogueEntry.optional(),
    workComplete: dialogueEntry.optional(),
    breakComplete: dialogueEntry.optional(),
    aside: dialogueEntry.optional(),
    water: dialogueEntry.optional(),
    takeBreak: dialogueEntry.optional(),
  })
  .strict();

const visitSchema = z
  .array(z.enum(VISIT_VARIANTS))
  .min(1, "visit must list at least one Scene variant.")
  .superRefine((items, ctx) => {
    if (new Set(items).size !== items.length) {
      ctx.addIssue({
        code: z.ZodIssueCode.custom,
        message: "visit variants must be unique.",
      });
    }
  });

const animationsSchema = z
  .object({
    idle: z.string().min(1),
    talk: z.string().min(1),
    walk: z.string().min(1).optional(),
  })
  .strict();

const playCountSchema = z.number().int().min(1);

const playsSchema = z
  .object({
    talk: playCountSchema,
    walk: playCountSchema.optional(),
    idle: playCountSchema.optional(),
  })
  .strict();

export const packageManifestSchema = z
  .object({
    format: z.union([
      z.literal(PACKAGE_FORMAT),
      z.literal(PACKAGE_FORMAT_LISTS),
      z.literal(PACKAGE_FORMAT_PLAYS),
      z.literal(PACKAGE_FORMAT_REMINDERS),
    ]),
    id: z.string().min(1).max(64).regex(PACKAGE_ID),
    displayName: z.string().min(1),
    version: z.string().regex(SEMVER, "Package version must be SemVer 2.0.0."),
    author: z.string().min(1).optional(),
    description: z.string().min(1).optional(),
    model: z
      .string()
      .min(1)
      .refine(isSafeRelativePath, "Model path must stay inside the Package folder."),
    visit: visitSchema,
    animations: animationsSchema,
    plays: playsSchema.optional(),
    dialogue: dialogueSchema.optional().default({}),
    presentation: z
      .object({
        rotateZDeg: z.number().finite().optional(),
      })
      .strict()
      .optional()
      .default({}),
  })
  .strict()
  .superRefine((manifest, ctx) => {
    const walkOn = listsWalkOn(manifest.visit);
    if (walkOn && !manifest.animations.walk) {
      ctx.addIssue({
        code: z.ZodIssueCode.custom,
        path: ["animations", "walk"],
        message: "walk is required when visit lists walk-on.",
      });
    }
    if (!walkOn && manifest.animations.walk) {
      ctx.addIssue({
        code: z.ZodIssueCode.custom,
        path: ["animations", "walk"],
        message: "walk is only allowed when visit lists walk-on.",
      });
    }
    if (
      manifest.format === PACKAGE_FORMAT_PLAYS ||
      manifest.format === PACKAGE_FORMAT_REMINDERS
    ) {
      if (!manifest.plays) {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["plays"],
          message:
            manifest.format === PACKAGE_FORMAT_REMINDERS
              ? "Format 4 records Play counts."
              : "Format 3 records Play counts.",
        });
      } else if (walkOn && manifest.plays.walk === undefined) {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["plays", "walk"],
          message: "walk is required when visit lists walk-on.",
        });
      } else if (!walkOn && manifest.plays.walk !== undefined) {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["plays", "walk"],
          message: "walk is only allowed when visit lists walk-on.",
        });
      }
    } else if (manifest.plays) {
      ctx.addIssue({
        code: z.ZodIssueCode.custom,
        path: ["plays"],
        message: "Play counts are format 3. Format 1 and format 2 mean one entrance Play, one talk Play, and no idle hold.",
      });
    }
    const dialogueLists =
      manifest.format === PACKAGE_FORMAT_LISTS ||
      manifest.format === PACKAGE_FORMAT_PLAYS ||
      manifest.format === PACKAGE_FORMAT_REMINDERS;
    for (const key of SCENE_DIALOGUE_KEYS) {
      const entry = manifest.dialogue[key];
      if (entry === undefined) {
        continue;
      }
      if (
        (key === "water" || key === "takeBreak") &&
        manifest.format !== PACKAGE_FORMAT_REMINDERS
      ) {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["dialogue", key],
          message: "water and takeBreak are format 4 Dialogue keys.",
        });
      }
      if (manifest.format === PACKAGE_FORMAT && typeof entry !== "string") {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["dialogue", key],
          message: "A format 1 Dialogue key is one sentence. A list is format 2.",
        });
      }
      if (dialogueLists && typeof entry === "string") {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["dialogue", key],
          message: "A format 2, format 3, or format 4 Dialogue key is a list of sentences.",
        });
      }
      if (
        key !== "workComplete" &&
        typeof entry === "object" &&
        !Array.isArray(entry) &&
        entry.longWork
      ) {
        ctx.addIssue({
          code: z.ZodIssueCode.custom,
          path: ["dialogue", key, "longWork"],
          message: "Long Work is a Tag on workComplete only.",
        });
      }
    }
  });

export type PackageManifest = z.infer<typeof packageManifestSchema>;

export type CharacterManifest = PackageManifest & {
  modelUrl: string;
};

export function listsWalkOn(visit: readonly VisitVariant[]): boolean {
  return visit.includes("walk-on");
}

export function selectVisitVariant(visit: readonly VisitVariant[]): VisitVariant {
  return listsWalkOn(visit) ? "walk-on" : "in-place";
}

export type PlayCounts = {
  talk: number;
  entrance: number;
  idle?: number;
};

export function playCounts(
  manifest: Pick<PackageManifest, "format" | "plays">,
): PlayCounts {
  if (
    (manifest.format !== PACKAGE_FORMAT_PLAYS &&
      manifest.format !== PACKAGE_FORMAT_REMINDERS) ||
    !manifest.plays
  ) {
    return { talk: 1, entrance: 1 };
  }

  return {
    talk: manifest.plays.talk,
    entrance: manifest.plays.walk ?? 1,
    idle: manifest.plays.idle,
  };
}

export function parsePackageManifest(value: unknown): PackageManifest {
  return packageManifestSchema.parse(value);
}

export function hydratePackage(
  manifest: PackageManifest,
  packageId: string,
  modelUrl = `/characters/${packageId}/${manifest.model}`,
): CharacterManifest {
  if (manifest.id !== packageId) {
    throw new Error(
      `Package folder "${packageId}" does not match Manifest id "${manifest.id}".`,
    );
  }

  return {
    ...manifest,
    modelUrl,
  };
}

export function packageFromData(
  value: unknown,
  packageId: string,
  modelUrl?: string,
): CharacterManifest {
  return hydratePackage(parsePackageManifest(value), packageId, modelUrl);
}

export function resolveClip(
  manifest: Pick<PackageManifest, "id" | "animations">,
  action: ActionName,
  clipNames: string[],
): string {
  const mapped = mappedClip(manifest.animations, action);
  if (!mapped) {
    throw new Error(
      `Character "${manifest.id}" has no Clip mapped for "${action}".`,
    );
  }
  if (clipNames.includes(mapped)) {
    return mapped;
  }

  const idleClip = manifest.animations.idle;
  if (action === "talk" && clipNames.includes(idleClip)) {
    return idleClip;
  }

  throw new Error(
    `Character "${manifest.id}" is missing clip "${mapped}" for "${action}".`,
  );
}

function mappedClip(
  animations: PackageManifest["animations"],
  action: ActionName,
): string | undefined {
  switch (action) {
    case "idle":
      return animations.idle;
    case "talk":
      return animations.talk;
    case "walk":
      return animations.walk;
  }
}

function isSafeRelativePath(value: string): boolean {
  return (
    !value.includes("..") &&
    !value.includes("\\") &&
    !value.includes(":") &&
    !value.startsWith("/") &&
    !value.includes("/") &&
    value.toLowerCase().endsWith(".glb")
  );
}
