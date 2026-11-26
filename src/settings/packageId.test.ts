import { describe, expect, test } from "bun:test";
import { packageIdFromDisplayName, RESERVED_PACKAGE_IDS } from "./packageId";

describe("package id from the whole display name", () => {
  test("keeps reserved names reserved and longer names distinct", () => {
    expect(packageIdFromDisplayName("Spider-Man")).toBe("spider-man");
    expect(RESERVED_PACKAGE_IDS.has("spider-man")).toBe(true);
    expect(packageIdFromDisplayName("Spider-Man No Way Home")).toBe(
      "spider-man-no-way-home",
    );
    expect(RESERVED_PACKAGE_IDS.has("spider-man-no-way-home")).toBe(false);
    expect(packageIdFromDisplayName("Spider-Man 1")).toBe("spider-man-1");
    expect(packageIdFromDisplayName("  Pebble! ")).toBe("pebble");
    expect(packageIdFromDisplayName("!!!")).toBeNull();
  });
});
