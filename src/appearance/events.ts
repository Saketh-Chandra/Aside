import { z } from "zod";

export const appearanceStartSchema = z.object({
  appearanceId: z.string().min(1),
  characterId: z.string().min(1),
});

export const appearanceCancelSchema = z.object({
  appearanceId: z.string().min(1),
  reason: z.string().min(1),
});

export type AppearanceStart = z.infer<typeof appearanceStartSchema>;
export type AppearanceCancel = z.infer<typeof appearanceCancelSchema>;
