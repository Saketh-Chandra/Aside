import { z } from "zod";

export const characterManifestSchema = z.object({
  id: z.string().min(1),
  displayName: z.string().min(1),
  modelUrl: z.string().min(1),
  animations: z.object({
    idle: z.string().min(1),
    walk: z.string().min(1),
    talk: z.string().min(1),
  }),
  dialogue: z.object({
    testAppearance: z.string().min(1),
  }),
});

export type CharacterManifest = z.infer<typeof characterManifestSchema>;

export function parseCharacterManifest(value: unknown): CharacterManifest {
  return characterManifestSchema.parse(value);
}

export function assertAnimationMapping(
  manifest: CharacterManifest,
  clipNames: string[],
): void {
  for (const [action, clipName] of Object.entries(manifest.animations)) {
    if (!clipNames.includes(clipName)) {
      throw new Error(
        `Character "${manifest.id}" is missing clip "${clipName}" for "${action}".`,
      );
    }
  }
}
