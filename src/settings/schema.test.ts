import { describe, expect, test } from "bun:test";
import { characterInventorySchema } from "./characters";
import { settingsInputSchema, settingsSchema, timerSnapshotSchema } from "./schema";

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
        waterEnabled: true,
        waterMinutes: 60,
        breakEnabled: true,
        breakActiveMinutes: 50,
        awayMinutes: 5,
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
        waterEnabled: true,
        waterMinutes: 60,
        breakEnabled: true,
        breakActiveMinutes: 50,
        awayMinutes: 5,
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

  test("accepts a character inventory with Scout selected", () => {
    const inventory = characterInventorySchema.parse({
      selectedId: "scout",
      pending: null,
      characters: [
        {
          id: "scout",
          displayName: "Scout",
          version: "0.1.0",
          author: "Aside",
          description: "An original checker robot.",
          source: "builtin",
          enabled: true,
          selected: true,
          available: true,
          installedPath: null,
          modelPath: null,
          model: "character.glb",
          visit: ["walk-on"],
          animations: { idle: "idle", talk: "talk", walk: "walk" },
          diagnostics: [],
        },
      ],
    });
    expect(inventory.selectedId).toBe("scout");
    expect(inventory.characters[0]?.visit).toEqual(["walk-on"]);
    expect(inventory.characters[0]?.animations?.walk).toBe("walk");
  });

  test("accepts schema v5 onboarding fields and defaults missing fields on v4", () => {
    const base = {
      workMinutes: 25,
      breakMinutes: 5,
      snoozeMinutes: 60,
      randomEnabled: true,
      randomActiveStartMinutes: 540,
      randomActiveEndMinutes: 1080,
      randomIntervalMinMinutes: 25,
      randomIntervalMaxMinutes: 55,
      randomDailyCap: 6,
      randomCooldownMinutes: 20,
      waterEnabled: true,
      waterMinutes: 60,
      breakEnabled: true,
      breakActiveMinutes: 50,
      awayMinutes: 5,
      startHidden: true,
    };

    const v5Incomplete = settingsSchema.parse({
      ...base,
      schemaVersion: 5,
      onboardingCompletedAt: null,
      onboardingVersion: 0,
    });
    expect(v5Incomplete.onboardingCompletedAt).toBeNull();
    expect(v5Incomplete.onboardingVersion).toBe(0);

    const v5Complete = settingsSchema.parse({
      ...base,
      schemaVersion: 5,
      onboardingCompletedAt: "2026-12-28T10:00:00Z",
      onboardingVersion: 1,
    });
    expect(v5Complete.onboardingCompletedAt).toBe("2026-12-28T10:00:00Z");
    expect(v5Complete.onboardingVersion).toBe(1);

    const v4 = settingsSchema.parse({ ...base, schemaVersion: 4 });
    expect(v4.onboardingCompletedAt).toBeNull();
    expect(v4.onboardingVersion).toBe(0);
    expect(v4.displayMode).toBe("primary");
    expect(v4.displayKey).toBeNull();

    const v6 = settingsSchema.parse({
      ...base,
      schemaVersion: 6,
      displayMode: "specific",
      displayKey: "\\\\.\\DISPLAY2|-1920,0|1920x1080|150",
    });
    expect(v6.displayMode).toBe("specific");
    expect(v6.displayKey).toBe("\\\\.\\DISPLAY2|-1920,0|1920x1080|150");
  });
});
