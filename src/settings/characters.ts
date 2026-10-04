import { z } from "zod";

export const diagnosticSchema = z.object({
  code: z.string().min(1),
  message: z.string().min(1),
  path: z.string().optional(),
  field: z.string().optional(),
  remedy: z.string().optional(),
});

export const characterRecordSchema = z.object({
  id: z.string().min(1),
  displayName: z.string().min(1),
  version: z.string().nullable().optional(),
  author: z.string().nullable().optional(),
  description: z.string().nullable().optional(),
  source: z.enum(["builtin", "imported", "development"]),
  enabled: z.boolean(),
  selected: z.boolean(),
  available: z.boolean(),
  installedPath: z.string().nullable().optional(),
  modelPath: z.string().nullable().optional(),
  model: z.string().nullable().optional(),
  diagnostics: z.array(diagnosticSchema),
});

export const characterInventorySchema = z.object({
  selectedId: z.string().min(1),
  pending: z
    .object({
      kind: z.enum(["reload", "remove"]),
      id: z.string().min(1),
    })
    .nullable()
    .optional(),
  characters: z.array(characterRecordSchema),
});

export const mutationResultSchema = z.object({
  status: z.enum(["applied", "waiting", "needsConfirmation", "failed"]),
  inventory: characterInventorySchema,
  diagnostics: z.array(diagnosticSchema),
});

export type Diagnostic = z.infer<typeof diagnosticSchema>;
export type CharacterRecord = z.infer<typeof characterRecordSchema>;
export type CharacterInventory = z.infer<typeof characterInventorySchema>;
export type MutationResult = z.infer<typeof mutationResultSchema>;
