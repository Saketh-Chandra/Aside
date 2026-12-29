import { describe, expect, test } from "bun:test";
import { packageIdFromDisplayName, RESERVED_PACKAGE_IDS } from "./packageId";

describe("package id from the whole display name", () => {
  test("keeps reserved names reserved and longer names distinct", () => {
    expect(packageIdFromDisplayName("Scout")).toBe("scout");
    expect(RESERVED_PACKAGE_IDS.has("scout")).toBe(true);
    expect(packageIdFromDisplayName("Scout MK II")).toBe("scout-mk-ii");
    expect(RESERVED_PACKAGE_IDS.has("scout-mk-ii")).toBe(false);
    expect(packageIdFromDisplayName("Fox")).toBe("fox");
    expect(RESERVED_PACKAGE_IDS.has("fox")).toBe(true);
    expect(packageIdFromDisplayName("Fox 2")).toBe("fox-2");
    expect(RESERVED_PACKAGE_IDS.has("fox-2")).toBe(false);
    expect(packageIdFromDisplayName("  Pebble! ")).toBe("pebble");
    expect(packageIdFromDisplayName("!!!")).toBeNull();
  });
});
