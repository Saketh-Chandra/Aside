import { describe, expect, test } from "bun:test";
import { settingsInputSchema, timerSnapshotSchema } from "./schema";

describe("settings schema", () => {
  test("accepts the canonical defaults", () => {
    expect(
      settingsInputSchema.parse({
        workMinutes: 25,
        breakMinutes: 5,
        snoozeMinutes: 60,
        randomEnabled: true,
        randomActiveStartMinutes: 9 * 60,
        randomActiveEndMinutes: 18 * 60,
        randomIntervalMinMinutes: 25,
        randomIntervalMaxMinutes: 55,
        randomDailyCap: 6,
        randomCooldownMinutes: 20,
      }).randomDailyCap,
    ).toBe(6);
  });

  test("rejects sub-minute or oversized intervals", () => {
    expect(() =>
      settingsInputSchema.parse({
        workMinutes: 0,
        breakMinutes: 5,
        snoozeMinutes: 60,
        randomEnabled: true,
        randomActiveStartMinutes: 540,
        randomActiveEndMinutes: 1080,
        randomIntervalMinMinutes: 25,
        randomIntervalMaxMinutes: 55,
        randomDailyCap: 6,
        randomCooldownMinutes: 20,
      }),
    ).toThrow();
  });

  test("accepts a ready timer snapshot from Rust", () => {
    expect(
      timerSnapshotSchema.parse({
        phase: "work",
        status: "ready",
        durationMinutes: 25,
        remainingMs: null,
        snoozed: false,
        snoozeUntilUtcMs: null,
        label: "Work ready",
        randomEnabled: true,
        randomPresentedToday: 0,
        randomDailyCap: 6,
      }).label,
    ).toBe("Work ready");
  });
});
