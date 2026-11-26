import { describe, expect, test } from "bun:test";
import type { CharacterRecord } from "./characters";
import { editDraft } from "./editDraft";

function character(overrides: Partial<CharacterRecord> = {}): CharacterRecord {
  return {
    id: "pebble",
    displayName: "Pebble",
    source: "imported",
    enabled: true,
    selected: false,
    available: true,
    diagnostics: [],
    modelPath: "C:\\Aside\\pebble\\character.glb",
    visit: ["walk-on"],
    animations: { idle: "Rest", talk: "Chat", walk: "Swing" },
    ...overrides,
  };
}

describe("edit draft", () => {
  test("starts from the installed model and the current Clip assignments", () => {
    expect(editDraft(character())).toEqual({
      displayName: "Pebble",
      sourceGlb: "C:\\Aside\\pebble\\character.glb",
      visit: "walk-on",
      idle: "Rest",
      talk: "Chat",
      entrance: "Swing",
      talkPlays: 1,
      entrancePlays: 1,
    });
  });

  test("keeps a saved idle hold and the talk and entrance counts", () => {
    const draft = editDraft(
      character({
        plays: { talk: 2, walk: 3, idle: 1 },
      }),
    );
    expect(draft.talkPlays).toBe(2);
    expect(draft.entrancePlays).toBe(3);
    expect(draft.idlePlays).toBe(1);
  });

  test("an in-place visit has no entrance", () => {
    const draft = editDraft(
      character({
        visit: ["in-place"],
        animations: { idle: "Rest", talk: "Chat" },
      }),
    );
    expect(draft.visit).toBe("in-place");
    expect(draft.entrance).toBe("");
  });

  test("a visit that lists both starts on walk-on", () => {
    expect(editDraft(character({ visit: ["in-place", "walk-on"] })).visit).toBe("walk-on");
  });
});
