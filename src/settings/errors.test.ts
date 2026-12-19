import { describe, expect, test } from "bun:test";
import { settingsInputSchema } from "./schema";
import { messageOf } from "./errors";

const valid = {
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
};

describe("settings error messages", () => {
  test("names the field and the allowed range", () => {
    const parsed = settingsInputSchema.safeParse({ ...valid, snoozeMinutes: 2 });
    expect(parsed.success).toBe(false);
    if (parsed.success) return;
    expect(messageOf(parsed.error)).toBe(
      "Snooze appearances must be between 5 and 480 minutes.",
    );
  });

  test("keeps a sentence that is already readable", () => {
    expect(messageOf(new Error("Active hours start must be before end."))).toBe(
      "Active hours start must be before end.",
    );
  });

  test("asks for a whole number when the value is not an integer", () => {
    const parsed = settingsInputSchema.safeParse({ ...valid, workMinutes: 1.5 });
    expect(parsed.success).toBe(false);
    if (parsed.success) return;
    expect(messageOf(parsed.error)).toBe("Work must be a whole number of minutes.");
  });
});
