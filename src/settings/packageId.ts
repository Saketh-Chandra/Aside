const PACKAGE_ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;

export const RESERVED_PACKAGE_IDS = new Set(["scout", "fox", "spider-man"]);

export function packageIdFromDisplayName(displayName: string): string | null {
  let slug = "";
  let pendingHyphen = false;
  for (const ch of displayName) {
    if (/^[a-zA-Z0-9]$/.test(ch)) {
      if (pendingHyphen && slug.length > 0) {
        slug += "-";
      }
      pendingHyphen = false;
      slug += ch.toLowerCase();
    } else if (slug.length > 0) {
      pendingHyphen = true;
    }
  }
  if (slug.length === 0 || slug.length > 64 || !PACKAGE_ID.test(slug)) {
    return null;
  }
  return slug;
}
