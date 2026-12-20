import { z } from "zod";

export const stageSchema = z.enum(["right", "left", "bottomRight", "bottomLeft"]);

export const appearancePreviewSchema = z.object({
  displayName: z.string().min(1),
  modelPath: z.string().min(1),
  visit: z.array(z.enum(["walk-on", "in-place"])).min(1),
  idle: z.string().min(1),
  talk: z.string().min(1),
  walk: z.string().min(1).optional(),
  talkPlays: z.number().int().min(1).optional(),
  entrancePlays: z.number().int().min(1).optional(),
  idlePlays: z.number().int().min(1).optional(),
});

export const reminderPayloadSchema = z.object({
  text: z.string().min(1),
  due: z.string().min(1),
  late: z.boolean(),
});

export const appearanceStartSchema = z.object({
  appearanceId: z.string().min(1),
  characterId: z.string().min(1),
  trigger: z.string().min(1),
  stage: stageSchema,
  longWork: z.boolean().optional().default(false),
  preview: appearancePreviewSchema.optional(),
  reminder: reminderPayloadSchema.optional(),
});

export const appearanceCancelSchema = z.object({
  appearanceId: z.string().min(1),
  reason: z.string().min(1),
});

export type Stage = z.infer<typeof stageSchema>;
export type AppearancePreview = z.infer<typeof appearancePreviewSchema>;
export type AppearanceStart = z.infer<typeof appearanceStartSchema>;
export type AppearanceCancel = z.infer<typeof appearanceCancelSchema>;
