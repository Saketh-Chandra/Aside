import { describe, expect, test } from "bun:test";
import {
  BUILTIN_PACKAGE_ID,
  DEVELOPMENT_PACKAGE_ID,
  isLoadablePackage,
  manifestFromPreview,
  manifestFromResolved,
} from "./loadPackage";

describe("loadable packages", () => {
  test("Scout is always loadable", () => {
    expect(isLoadablePackage(BUILTIN_PACKAGE_ID)).toBe(true);
  });

  test("unknown ids are not loadable", () => {
    expect(isLoadablePackage("unknown")).toBe(false);
  });

  test("Fox and Spider-Man are only loadable when development Packages are enabled", () => {
    const debug =
      import.meta.env.DEV === true ||
      import.meta.env.TAURI_ENV_DEBUG === "true";
    expect(isLoadablePackage("fox")).toBe(debug);
    expect(isLoadablePackage(DEVELOPMENT_PACKAGE_ID)).toBe(debug);
  });

  test("a preview manifest uses the form Clips and the model url", () => {
    const manifest = manifestFromPreview(
      {
        displayName: "Pebble",
        visit: ["in-place"],
        idle: "Rest",
        talk: "Chat",
      },
      "asset://local/pebble.glb",
    );
    expect(manifest.id).toBe("preview");
    expect(manifest.modelUrl).toBe("asset://local/pebble.glb");
    expect(manifest.visit).toEqual(["in-place"]);
    expect(manifest.animations.walk).toBeUndefined();
    expect(manifest.animations.talk).toBe("Chat");
  });

  test("a preview keeps the form's Play counts without a saved Package", () => {
    const manifest = manifestFromPreview(
      {
        displayName: "Pebble",
        visit: ["walk-on"],
        idle: "Rest",
        talk: "Chat",
        walk: "Swing",
        talkPlays: 2,
        entrancePlays: 1,
        idlePlays: 1,
      },
      "asset://local/pebble.glb",
    );
    expect(manifest.format).toBe(3);
    expect(manifest.plays).toEqual({ talk: 2, walk: 1, idle: 1 });
  });

  test("default preview counts stay format 1", () => {
    const manifest = manifestFromPreview(
      {
        displayName: "Pebble",
        visit: ["walk-on"],
        idle: "Rest",
        talk: "Chat",
        walk: "Swing",
        talkPlays: 1,
        entrancePlays: 1,
      },
      "asset://local/pebble.glb",
    );
    expect(manifest.format).toBe(1);
    expect(manifest.plays).toBeUndefined();
  });

  test("an imported format 4 Package keeps water and takeBreak", () => {
    const manifest = manifestFromResolved({
      id: "ripple",
      displayName: "Ripple",
      version: "0.1.0",
      model: "character.glb",
      modelPath: "C:\\Aside\\ripple\\character.glb",
      bundled: false,
      format: 4,
      visit: ["in-place"],
      animations: { idle: "idle", talk: "idle" },
      plays: { talk: 1 },
      dialogue: {
        water: "There's water if you want it.",
        takeBreak: "You've been at this a while. Step away.",
      },
    });
    expect(manifest.format).toBe(4);
    expect(manifest.dialogue.water).toEqual(["There's water if you want it."]);
    expect(manifest.dialogue.takeBreak).toEqual([
      "You've been at this a while. Step away.",
    ]);
    expect(manifest.plays).toEqual({ talk: 1 });
  });
});
