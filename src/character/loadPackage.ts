import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import {
  hydratePackage,
  PACKAGE_FORMAT,
  parsePackageManifest,
  type CharacterManifest,
} from "./manifest";

export const PACKAGE_LOAD_TIMEOUT_MS = 20_000;

export const BUILTIN_PACKAGE_ID = "scout";
export const FOX_PACKAGE_ID = "fox";

export function abortSignalForLoad(signal?: AbortSignal): AbortSignal {
  const timeout = AbortSignal.timeout(PACKAGE_LOAD_TIMEOUT_MS);
  if (!signal) {
    return timeout;
  }
  if (typeof AbortSignal.any === "function") {
    return AbortSignal.any([signal, timeout]);
  }
  return signal;
}

export function developmentPackagesEnabled(): boolean {
  return (
    import.meta.env.DEV === true ||
    import.meta.env.TAURI_ENV_DEBUG === "true"
  );
}

export function isLoadablePackage(packageId: string): boolean {
  if (packageId === BUILTIN_PACKAGE_ID) {
    return true;
  }

  return packageId === FOX_PACKAGE_ID && developmentPackagesEnabled();
}

export function manifestFromResolved(
  resolved: ImportedCharacter,
): CharacterManifest {
  const walkOn = resolved.visit.includes("walk-on");
  const plays = resolvedPlays(resolved.plays) ?? {
    talk: 1,
    ...(walkOn ? { walk: 1 } : {}),
  };
  return hydratePackage(
    parsePackageManifest({
      format: PACKAGE_FORMAT,
      id: resolved.id,
      displayName: resolved.displayName,
      version: resolved.version,
      author: resolved.author,
      description: resolved.description,
      model: resolved.model,
      visit: resolved.visit,
      animations: resolved.animations,
      plays,
      dialogue: dialogueLists(resolved.dialogue),
      presentation: resolved.presentation ?? {},
    }),
    resolved.id,
    resolved.modelPath ? resolved.modelPath : `/characters/${resolved.id}/${resolved.model}`,
  );
}

export async function loadPackage(
  packageId: string,
  signal?: AbortSignal,
): Promise<CharacterManifest> {
  if (isLoadablePackage(packageId)) {
    const response = await fetch(`/characters/${packageId}/manifest.json`, {
      signal: abortSignalForLoad(signal),
    });
    if (!response.ok) {
      throw new Error(`Failed to load Package "${packageId}".`);
    }

    return hydratePackage(parsePackageManifest(await response.json()), packageId);
  }

  const resolved = await invoke<ImportedCharacter>("resolve_character", {
    id: packageId,
  });
  if (signal?.aborted) {
    throw new DOMException("The operation was aborted.", "AbortError");
  }

  const manifest = manifestFromResolved(resolved);

  if (resolved.bundled) {
    return manifest;
  }

  if (!resolved.modelPath) {
    throw new Error(`Imported Character "${packageId}" is missing a model path.`);
  }

  return hydratePackage(manifest, packageId, convertFileSrc(resolved.modelPath));
}

export const PREVIEW_PACKAGE_ID = "preview";

export function manifestFromPreview(
  preview: {
    displayName: string;
    visit: CharacterManifest["visit"];
    idle: string;
    talk: string;
    walk?: string;
    talkPlays?: number;
    entrancePlays?: number;
    idlePlays?: number;
  },
  modelUrl: string,
): CharacterManifest {
  const walkOn = preview.visit.includes("walk-on");
  const plays = {
    talk: preview.talkPlays ?? 1,
    ...(walkOn ? { walk: preview.entrancePlays ?? 1 } : {}),
    ...(preview.idlePlays !== undefined ? { idle: preview.idlePlays } : {}),
  };
  return hydratePackage(
    parsePackageManifest({
      format: PACKAGE_FORMAT,
      id: PREVIEW_PACKAGE_ID,
      displayName: preview.displayName,
      version: "0.1.0",
      model: "character.glb",
      visit: preview.visit,
      animations: {
        idle: preview.idle,
        talk: preview.talk,
        ...(preview.walk ? { walk: preview.walk } : {}),
      },
      plays,
    }),
    PREVIEW_PACKAGE_ID,
    modelUrl,
  );
}

type ImportedCharacter = {
  id: string;
  displayName: string;
  version: string;
  model: string;
  modelPath?: string | null;
  bundled: boolean;
  author?: string;
  description?: string;
  visit: CharacterManifest["visit"];
  animations: CharacterManifest["animations"];
  format?: number;
  dialogue?: Record<string, string | string[] | { lines: string[]; longWork?: string[] }>;
  presentation?: CharacterManifest["presentation"];
  plays?: {
    talk: number;
    walk?: number | null;
    idle?: number | null;
  } | null;
};

function resolvedPlays(
  plays: ImportedCharacter["plays"],
): { talk: number; walk?: number; idle?: number } | undefined {
  if (!plays) {
    return undefined;
  }

  return {
    talk: plays.talk,
    ...(plays.walk != null ? { walk: plays.walk } : {}),
    ...(plays.idle != null ? { idle: plays.idle } : {}),
  };
}

function dialogueLists(
  dialogue: ImportedCharacter["dialogue"],
): CharacterManifest["dialogue"] {
  const lists: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(dialogue ?? {})) {
    lists[key] = typeof value === "string" ? [value] : value;
  }
  return lists as CharacterManifest["dialogue"];
}
