import { z } from "zod";

export const stageSchema = z.enum(["right", "left", "bottomRight", "bottomLeft"]);

export const appearanceStartSchema = z.object({
  appearanceId: z.string().min(1),
  characterId: z.string().min(1),
  trigger: z.string().min(1),
  stage: stageSchema,
});

export const appearanceCancelSchema = z.object({
  appearanceId: z.string().min(1),
  reason: z.string().min(1),
});

export type Stage = z.infer<typeof stageSchema>;
export type AppearanceStart = z.infer<typeof appearanceStartSchema>;
export type AppearanceCancel = z.infer<typeof appearanceCancelSchema>;
