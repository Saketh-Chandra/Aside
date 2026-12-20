import { describe, expect, test } from "bun:test";
import { appearanceCancelSchema, appearanceStartSchema } from "./events";

describe("appearance event payloads", () => {
  test("accepts a start payload from Rust", () => {
    expect(
      appearanceStartSchema.parse({
        appearanceId: "appearance-1",
        characterId: "fox",
        trigger: "tray.test",
        stage: "right",
      }),
    ).toEqual({
      appearanceId: "appearance-1",
      characterId: "fox",
      trigger: "tray.test",
      stage: "right",
      longWork: false,
    });
  });

  test("accepts a corner stage", () => {
    expect(
      appearanceStartSchema.parse({
        appearanceId: "appearance-1",
        characterId: "fox",
        trigger: "random.appearance",
        stage: "bottomLeft",
      }).stage,
    ).toBe("bottomLeft");
  });

  test("rejects an empty appearance id", () => {
    expect(() =>
      appearanceStartSchema.parse({
        appearanceId: "",
        characterId: "fox",
        trigger: "tray.test",
        stage: "right",
      }),
    ).toThrow();
  });

  test("rejects an unknown stage", () => {
    expect(() =>
      appearanceStartSchema.parse({
        appearanceId: "appearance-1",
        characterId: "fox",
        trigger: "tray.test",
        stage: "top",
      }),
    ).toThrow();
  });

  test("accepts a cancel payload from Rust", () => {
    expect(
      appearanceCancelSchema.parse({
        appearanceId: "appearance-1",
        reason: "tray-send-away",
      }).reason,
    ).toBe("tray-send-away");
  });

  test("accepts a Personal reminder payload", () => {
    const start = appearanceStartSchema.parse({
      appearanceId: "appearance-3",
      characterId: "scout",
      trigger: "reminder.personal",
      stage: "right",
      reminder: { text: "Call mom", due: "3:00 PM", late: true },
    });
    expect(start.reminder?.text).toBe("Call mom");
    expect(start.reminder?.late).toBe(true);
  });

  test("accepts a preview of the Settings form", () => {
    const start = appearanceStartSchema.parse({
      appearanceId: "appearance-2",
      characterId: "preview",
      trigger: "tray.test",
      stage: "right",
      preview: {
        displayName: "Pebble",
        modelPath: "C:\\models\\pebble.glb",
        visit: ["walk-on"],
        idle: "Rest",
        talk: "Chat",
        walk: "Swing",
      },
    });
    expect(start.preview?.walk).toBe("Swing");
    expect(start.characterId).toBe("preview");
  });
});
