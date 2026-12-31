import { z } from "zod";

export const displayModeSchema = z.enum(["primary", "cursor", "specific"]);
export type DisplayMode = z.infer<typeof displayModeSchema>;

export const settingsInputSchema = z.object({
  workMinutes: z.number().int().min(1).max(180),
  breakMinutes: z.number().int().min(1).max(180),
  snoozeMinutes: z.number().int().min(5).max(480),
  randomEnabled: z.boolean(),
  randomActiveStartMinutes: z.number().int().min(0).max(24 * 60 - 1),
  randomActiveEndMinutes: z.number().int().min(0).max(24 * 60 - 1),
  randomIntervalMinMinutes: z.number().int().min(1).max(180),
  randomIntervalMaxMinutes: z.number().int().min(1).max(180),
  randomDailyCap: z.number().int().min(1).max(24),
  randomCooldownMinutes: z.number().int().min(1).max(480),
  waterEnabled: z.boolean(),
  waterMinutes: z.number().int().min(1).max(180),
  breakEnabled: z.boolean(),
  breakActiveMinutes: z.number().int().min(1).max(180),
  awayMinutes: z.number().int().min(1).max(180),
  startHidden: z.boolean().optional().default(true),
  displayMode: displayModeSchema.optional().default("primary"),
  displayKey: z.string().nullable().optional().default(null),
});

export const settingsSchema = settingsInputSchema.extend({
  schemaVersion: z.union([
    z.literal(1),
    z.literal(2),
    z.literal(3),
    z.literal(4),
    z.literal(5),
    z.literal(6),
  ]),
  onboardingCompletedAt: z.string().nullable().optional().default(null),
  onboardingVersion: z.number().int().min(0).optional().default(0),
});

export const timerSnapshotSchema = z.object({
  phase: z.enum(["work", "break"]),
  status: z.enum(["ready", "running", "paused"]),
  durationMinutes: z.number().int(),
  remainingMs: z.number().int().nullable(),
  snoozed: z.boolean(),
  snoozeUntilUtcMs: z.number().int().nullable(),
  label: z.string().min(1),
  randomEnabled: z.boolean(),
  randomPresentedToday: z.number().int(),
  randomDailyCap: z.number().int(),
});

export type SettingsInput = z.infer<typeof settingsInputSchema>;
export type Settings = z.infer<typeof settingsSchema>;
export type TimerSnapshot = z.infer<typeof timerSnapshotSchema>;
