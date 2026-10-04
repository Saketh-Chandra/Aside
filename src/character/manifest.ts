import { z } from "zod";

export const PACKAGE_FORMAT = 1;

export const ACTION_NAMES = ["idle", "walk", "talk"] as const;
export type ActionName = (typeof ACTION_NAMES)[number];

export const VISIT_VARIANTS = ["walk-on", "in-place"] as const;
export type VisitVariant = (typeof VISIT_VARIANTS)[number];

export const SCENE_DIALOGUE_KEYS = [
  "testAppearance",
  "workComplete",
  "breakComplete",
  "aside",
] as const;
export type SceneDialogueKey = (typeof SCENE_DIALOGUE_KEYS)[number];

const PACKAGE_ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const SEMVER =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-((?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(?:\.(?:0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*))?(?:\+([0-9a-zA-Z-]+(?:\.[0-9a-zA-Z-]+)*))?$/;

const dialogueSchema = z
  .object({
    testAppearance: z.string().min(1).optional(),
    workComplete: z.string().min(1).optional(),
    breakComplete: z.string().min(1).optional(),
    aside: z.string().min(1).optional(),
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

export const packageManifestSchema = z
  .object({
    format: z.literal(PACKAGE_FORMAT),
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
