import { z } from "zod";

export const PACKAGE_FORMAT = 0;

export const ACTION_NAMES = ["idle", "walk", "talk"] as const;
export type ActionName = (typeof ACTION_NAMES)[number];

export const SCENE_DIALOGUE_KEYS = [
  "testAppearance",
  "workComplete",
  "breakComplete",
  "aside",
] as const;
export type SceneDialogueKey = (typeof SCENE_DIALOGUE_KEYS)[number];

const dialogueSchema = z.object({
  testAppearance: z.string().min(1).optional(),
  workComplete: z.string().min(1).optional(),
  breakComplete: z.string().min(1).optional(),
  aside: z.string().min(1).optional(),
});

export const packageManifestSchema = z.object({
  format: z.literal(PACKAGE_FORMAT),
  id: z.string().min(1),
  displayName: z.string().min(1),
  model: z
    .string()
    .min(1)
    .refine(isSafeRelativePath, "Model path must stay inside the Package folder."),
  animations: z.object({
    idle: z.string().min(1),
    walk: z.string().min(1),
    talk: z.string().min(1),
  }),
  dialogue: dialogueSchema.optional().default({}),
  presentation: z
    .object({
      rotateZDeg: z.number().optional(),
    })
    .optional()
    .default({}),
});

export type PackageManifest = z.infer<typeof packageManifestSchema>;

export type CharacterManifest = PackageManifest & {
  modelUrl: string;
};

export function parsePackageManifest(value: unknown): PackageManifest {
  return packageManifestSchema.parse(value);
}

export function hydratePackage(
  manifest: PackageManifest,
  packageId: string,
): CharacterManifest {
  if (manifest.id !== packageId) {
    throw new Error(
      `Package folder "${packageId}" does not match Manifest id "${manifest.id}".`,
    );
  }

  return {
    ...manifest,
    modelUrl: `/characters/${packageId}/${manifest.model}`,
  };
}

export function packageFromData(
  value: unknown,
  packageId: string,
): CharacterManifest {
  return hydratePackage(parsePackageManifest(value), packageId);
}

export function resolveClip(
  manifest: Pick<PackageManifest, "id" | "animations">,
  action: ActionName,
  clipNames: string[],
): string {
  const mapped = manifest.animations[action];
  if (clipNames.includes(mapped)) {
    return mapped;
  }

  const idleClip = manifest.animations.idle;
  if (action !== "idle" && clipNames.includes(idleClip)) {
    return idleClip;
  }

  throw new Error(
    `Character "${manifest.id}" is missing clip "${mapped}" for "${action}".`,
  );
}

function isSafeRelativePath(value: string): boolean {
  return (
    !value.includes("..") &&
    !value.includes("\\") &&
    !value.includes(":") &&
    !value.startsWith("/") &&
    !value.includes("/")
  );
}
