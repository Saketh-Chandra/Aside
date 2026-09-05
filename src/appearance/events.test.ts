import { describe, expect, test } from "bun:test";
import { appearanceCancelSchema, appearanceStartSchema } from "./events";

describe("appearance event payloads", () => {
  test("accepts a start payload from Rust", () => {
    expect(
      appearanceStartSchema.parse({
        appearanceId: "appearance-1",
        characterId: "fox",
      }),
    ).toEqual({
      appearanceId: "appearance-1",
      characterId: "fox",
    });
  });

  test("rejects an empty appearance id", () => {
    expect(() =>
      appearanceStartSchema.parse({ appearanceId: "", characterId: "fox" }),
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
});
