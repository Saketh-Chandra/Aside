import { describe, expect, test } from "bun:test";
import {
  packageFromData,
  parsePackageManifest,
  playCounts,
  resolveClip,
  selectVisitVariant,
} from "./manifest";

const foxPath = "public/characters/fox/manifest.json";
const scoutPath = "public/characters/scout/manifest.json";

const walkOn = {
  format: 1,
  id: "fox",
  displayName: "Fox",
  version: "0.1.0",
  model: "Fox.glb",
  visit: ["walk-on"],
  animations: { idle: "Survey", walk: "Walk", talk: "Survey" },
} as const;

describe("package manifest", () => {
  test("loads the Scout Package from disk", async () => {
    const scout = packageFromData(await Bun.file(scoutPath).json(), "scout");
    expect(scout.id).toBe("scout");
    expect(scout.format).toBe(4);
    expect(scout.version).toBe("0.2.0");
    expect(scout.visit).toEqual(["walk-on"]);
    expect(scout.displayName).toBe("Scout");
    expect(scout.modelUrl).toBe("/characters/scout/character.glb");
    expect(scout.animations).toEqual({
      idle: "idle",
      walk: "walk",
      talk: "talk",
    });
    expect(scout.plays).toEqual({ talk: 1, walk: 1 });
    expect(Array.isArray(scout.dialogue.water)).toBe(true);
    expect(Array.isArray(scout.dialogue.takeBreak)).toBe(true);
  });

  test("loads the Fox Package from disk", async () => {
    const fox = packageFromData(await Bun.file(foxPath).json(), "fox");
    expect(fox.id).toBe("fox");
    expect(fox.format).toBe(1);
    expect(fox.visit).toEqual(["walk-on"]);
    expect(fox.modelUrl).toBe("/characters/fox/Fox.glb");
    expect(fox.animations.walk).toBe("Walk");
  });

  test("preserves presentation rotateZDeg on a Package", () => {
    const rotated = packageFromData(
      {
        format: 1,
        id: "rotated-bot",
        displayName: "Rotated Bot",
        version: "0.1.0",
        model: "character.glb",
        visit: ["walk-on"],
        animations: { idle: "idle", walk: "walk", talk: "talk" },
        presentation: { rotateZDeg: 180 },
      },
      "rotated-bot",
    );
    expect(rotated.id).toBe("rotated-bot");
    expect(rotated.visit).toEqual(["walk-on"]);
    expect(rotated.modelUrl).toBe("/characters/rotated-bot/character.glb");
    expect(rotated.presentation.rotateZDeg).toBe(180);
  });

  test("accepts an in-place Package without a walk mapping", () => {
    const still = parsePackageManifest({
      format: 1,
      id: "still-bot",
      displayName: "Still Bot",
      version: "0.1.0",
      model: "character.glb",
      visit: ["in-place"],
      animations: { idle: "Idle", talk: "Talk" },
    });
    expect(still.visit).toEqual(["in-place"]);
    expect(still.animations.walk).toBeUndefined();
  });

  test("prefers walk-on when both variants are listed", () => {
    expect(selectVisitVariant(["in-place", "walk-on"])).toBe("walk-on");
    expect(selectVisitVariant(["in-place"])).toBe("in-place");
  });

  test("rejects a folder that does not match the Manifest id", async () => {
    const foxJson = await Bun.file(foxPath).json();
    expect(() => packageFromData(foxJson, "other-bot")).toThrow(/does not match/);
  });

  test("rejects Format 0", () => {
    expect(() =>
      parsePackageManifest({
        format: 0,
        id: "fox",
        displayName: "Fox",
        version: "0.1.0",
        model: "Fox.glb",
        animations: { idle: "Survey", walk: "Walk", talk: "Survey" },
      }),
    ).toThrow();
  });

  test("rejects a missing format", () => {
    expect(() =>
      parsePackageManifest({
        id: "fox",
        displayName: "Fox",
        version: "0.1.0",
        model: "Fox.glb",
        visit: ["walk-on"],
        animations: { idle: "Survey", walk: "Walk", talk: "Survey" },
      }),
    ).toThrow();
  });

  test("rejects a missing Package version", () => {
    expect(() => parsePackageManifest({ ...walkOn, version: undefined })).toThrow();
  });

  test("rejects an unknown Manifest field", () => {
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        capability: true,
      }),
    ).toThrow();
  });

  test("rejects a model path that leaves the Package folder", () => {
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        model: "../secret.glb",
      }),
    ).toThrow();
  });

  test("rejects walk-on without a walk mapping", () => {
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        animations: { idle: "Survey", talk: "Survey" },
      }),
    ).toThrow();
  });

  test("rejects a walk mapping on an in-place-only Package", () => {
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        visit: ["in-place"],
      }),
    ).toThrow();
  });

  test("rejects an empty visit list", () => {
    expect(() => parsePackageManifest({ ...walkOn, visit: [] })).toThrow();
  });

  test("format 1 and format 2 mean one Play and no idle hold", () => {
    const fox = parsePackageManifest(walkOn);
    expect(playCounts(fox)).toEqual({ talk: 1, entrance: 1 });
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        plays: { talk: 2, walk: 1 },
      }),
    ).toThrow(/format 3/);
  });

  test("format 3 records talk, entrance, and an optional idle hold", () => {
    const paced = parsePackageManifest({
      ...walkOn,
      format: 3,
      dialogue: { aside: ["Still here."] },
      plays: { talk: 2, walk: 2, idle: 1 },
    });
    expect(playCounts(paced)).toEqual({ talk: 2, entrance: 2, idle: 1 });
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        format: 3,
        plays: { talk: 2, walk: 1 },
        dialogue: { aside: "One sentence is format 1." },
      }),
    ).toThrow(/list of sentences/);
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        format: 3,
        plays: { talk: 0, walk: 1 },
      }),
    ).toThrow();
    expect(() =>
      parsePackageManifest({
        format: 3,
        id: "still-bot",
        displayName: "Still Bot",
        version: "0.1.0",
        model: "character.glb",
        visit: ["in-place"],
        animations: { idle: "Idle", talk: "Talk" },
        plays: { talk: 1, walk: 2 },
      }),
    ).toThrow(/walk-on/);
  });

  test("format 4 keeps format 3 Play counts and adds water and takeBreak", () => {
    const reminded = parsePackageManifest({
      ...walkOn,
      format: 4,
      dialogue: {
        water: ["There's water if you want it."],
        takeBreak: { lines: ["You've been at this a while. Step away."] },
      },
      plays: { talk: 2, walk: 1 },
    });
    expect(playCounts(reminded)).toEqual({ talk: 2, entrance: 1 });
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        format: 3,
        plays: { talk: 1, walk: 1 },
        dialogue: { water: ["There's water if you want it."] },
      }),
    ).toThrow(/format 4/);
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        format: 4,
        plays: { talk: 1, walk: 1 },
        dialogue: { water: "There's water if you want it." },
      }),
    ).toThrow(/list of sentences/);
    expect(() =>
      parsePackageManifest({
        ...walkOn,
        format: 4,
        dialogue: { water: ["There's water if you want it."] },
      }),
    ).toThrow(/Play counts/);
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

  test("falls back to the idle Clip only for a missing talk Clip", () => {
    expect(resolveClip(fox, "talk", ["Survey"])).toBe("Survey");
    expect(() => resolveClip(fox, "walk", ["Survey", "Run"])).toThrow(/Walk/);
  });

  test("fails when the idle Clip is missing", () => {
    expect(() => resolveClip(fox, "idle", ["Walk", "Run"])).toThrow(/Survey/);
    expect(() => resolveClip(fox, "walk", ["Run"])).toThrow(/Walk/);
  });

  test("fails when walk is requested without a mapping", () => {
    expect(() =>
      resolveClip(
        { id: "still", animations: { idle: "Idle", talk: "Talk" } },
        "walk",
        ["Idle", "Talk"],
      ),
    ).toThrow(/no Clip mapped/);
  });
});
