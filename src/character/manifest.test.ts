import { describe, expect, test } from "bun:test";
import {
  assertAnimationMapping,
  parseCharacterManifest,
} from "./manifest";
import { foxManifest } from "./fox";

describe("character manifest", () => {
  test("accepts the Fox fixture", () => {
    expect(foxManifest.id).toBe("fox");
    expect(foxManifest.animations.walk).toBe("Walk");
  });

  test("rejects missing animation mappings", () => {
    expect(() =>
      parseCharacterManifest({
        ...foxManifest,
        animations: { idle: "Survey", walk: "" },
      }),
    ).toThrow();
  });

  test("rejects unmapped clip names against a loaded GLB", () => {
    expect(() =>
      assertAnimationMapping(foxManifest, ["Survey", "Run"]),
    ).toThrow(/Walk/);
  });

  test("accepts mapped clip names from a loaded GLB", () => {
    expect(() =>
      assertAnimationMapping(foxManifest, ["Survey", "Walk", "Run"]),
    ).not.toThrow();
  });
});
