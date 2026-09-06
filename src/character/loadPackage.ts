import {
  hydratePackage,
  parsePackageManifest,
  type CharacterManifest,
} from "./manifest";

export const PACKAGE_LOAD_TIMEOUT_MS = 20_000;

export const BUILTIN_PACKAGE_ID = "fox";
export const DEVELOPMENT_PACKAGE_ID = "spider-man";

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

  return (
    packageId === DEVELOPMENT_PACKAGE_ID && developmentPackagesEnabled()
  );
}

export async function loadPackage(
  packageId: string,
  signal?: AbortSignal,
): Promise<CharacterManifest> {
  if (!isLoadablePackage(packageId)) {
    throw new Error(`Unknown character "${packageId}".`);
  }

  const response = await fetch(`/characters/${packageId}/manifest.json`, {
    signal: abortSignalForLoad(signal),
  });
  if (!response.ok) {
    throw new Error(`Failed to load Package "${packageId}".`);
  }

  return hydratePackage(parsePackageManifest(await response.json()), packageId);
}
