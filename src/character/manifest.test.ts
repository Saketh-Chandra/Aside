import { describe, expect, test } from "bun:test";
import {
  packageFromData,
  parsePackageManifest,
  resolveClip,
} from "./manifest";

const foxPath = "public/characters/fox/manifest.json";
const spiderPath = "public/characters/spider-man/manifest.json";

describe("package manifest", () => {
  test("loads the Fox Package from disk", async () => {
    const fox = packageFromData(await Bun.file(foxPath).json(), "fox");
    expect(fox.id).toBe("fox");
    expect(fox.format).toBe(0);
    expect(fox.modelUrl).toBe("/characters/fox/Fox.glb");
    expect(fox.animations.walk).toBe("Walk");
  });

  test("loads the Spider-Man development Package from disk", async () => {
    const spider = packageFromData(
      await Bun.file(spiderPath).json(),
      "spider-man",
    );
    expect(spider.id).toBe("spider-man");
    expect(spider.modelUrl).toBe("/characters/spider-man/character.glb");
    expect(spider.presentation.rotateZDeg).toBe(180);
  });

  test("rejects a folder that does not match the Manifest id", async () => {
    const foxJson = await Bun.file(foxPath).json();
    expect(() => packageFromData(foxJson, "spider-man")).toThrow(/does not match/);
  });

  test("rejects a missing format", () => {
    expect(() =>
      parsePackageManifest({
        id: "fox",
        displayName: "Fox",
        model: "Fox.glb",
        animations: { idle: "Survey", walk: "Walk", talk: "Survey" },
      }),
    ).toThrow();
  });

  test("rejects a model path that leaves the Package folder", () => {
    expect(() =>
      parsePackageManifest({
        format: 0,
        id: "fox",
        displayName: "Fox",
        model: "../secret.glb",
        animations: { idle: "Survey", walk: "Walk", talk: "Survey" },
      }),
    ).toThrow();
  });

  test("rejects missing Action keys", () => {
    expect(() =>
      parsePackageManifest({
        format: 0,
        id: "fox",
        displayName: "Fox",
        model: "Fox.glb",
        animations: { idle: "Survey", walk: "" },
      }),
    ).toThrow();
  });
});

describe("resolveClip", () => {
  const fox = {
    id: "fox",
    animations: { idle: "Survey", walk: "Walk", talk: "Survey" },
  };

  test("uses the mapped Clip when it exists", () => {
    expect(resolveClip(fox, "walk", ["Survey", "Walk", "Run"])).toBe("Walk");
  });

  test("falls back to the idle Clip when another Action's Clip is missing", () => {
    expect(resolveClip(fox, "walk", ["Survey", "Run"])).toBe("Survey");
    expect(resolveClip(fox, "talk", ["Survey"])).toBe("Survey");
  });

  test("fails when the idle Clip is missing", () => {
    expect(() => resolveClip(fox, "idle", ["Walk", "Run"])).toThrow(/Survey/);
    expect(() => resolveClip(fox, "walk", ["Run"])).toThrow(/Walk/);
  });
});
