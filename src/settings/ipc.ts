import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { z } from "zod";
import { SCENE_DIALOGUE_KEYS } from "../character/manifest";
import {
  characterInventorySchema,
  mutationResultSchema,
  type CharacterInventory,
  type MutationResult,
} from "./characters";
import {
  settingsInputSchema,
  settingsSchema,
  timerSnapshotSchema,
  type Settings,
  type SettingsInput,
  type TimerSnapshot,
} from "./schema";

export async function loadSettings(): Promise<Settings> {
  return settingsSchema.parse(await invoke("get_settings"));
}

export async function saveSettings(input: SettingsInput): Promise<Settings> {
  return settingsSchema.parse(
    await invoke("save_settings", {
      input: settingsInputSchema.parse(input),
    }),
  );
}

export async function loadTimerSnapshot(): Promise<TimerSnapshot> {
  return timerSnapshotSchema.parse(await invoke("get_timer_snapshot"));
}

export function reportSettingsReady() {
  return invoke("settings_ready");
}

export async function loadCharacterInventory(): Promise<CharacterInventory> {
  return characterInventorySchema.parse(await invoke("get_character_inventory"));
}

export async function pickCharacterFolder(title: string): Promise<string | null> {
  const selected = await open({
    directory: true,
    multiple: false,
    title,
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickGlb(): Promise<string | null> {
  const selected = await open({
    directory: false,
    multiple: false,
    title: "Choose a GLB model",
    filters: [{ name: "GLB", extensions: ["glb"] }],
  });
  return typeof selected === "string" ? selected : null;
}

export async function listGlbClips(path: string): Promise<string[]> {
  return z.array(z.string()).parse(await invoke("list_glb_clips", { path }));
}

export async function authorCharacter(input: {
  sourceGlb: string;
  displayName: string;
  visit: "walk-on" | "in-place";
  idle: string;
  talk: string;
  entrance?: string;
  talkPlays: number;
  entrancePlays: number;
  idlePlays?: number | null;
  confirmReplace: boolean;
}): Promise<MutationResult> {
  return mutationResultSchema.parse(await invoke("author_character", { input }));
}

export async function testAuthoredAppearance(input: {
  sourceGlb: string;
  displayName: string;
  visit: "walk-on" | "in-place";
  idle: string;
  talk: string;
  entrance?: string;
  talkPlays: number;
  entrancePlays: number;
  idlePlays?: number | null;
}): Promise<void> {
  await invoke("test_authored_appearance", { input });
}

const catalogLineSchema = z.object({
  key: z.enum(SCENE_DIALOGUE_KEYS),
  text: z.string().min(1),
  longWork: z.boolean().optional().default(false),
});

export async function loadLineCatalogAdditions() {
  return z.array(catalogLineSchema).parse(await invoke("get_line_catalog_additions"));
}

export async function addLineCatalogSentence(input: {
  key: (typeof SCENE_DIALOGUE_KEYS)[number];
  text: string;
  longWork: boolean;
}) {
  return catalogLineSchema.parse(await invoke("add_line_catalog_sentence", input));
}

export async function getLineCatalogAdditions() {
  return loadLineCatalogAdditions();
}

export async function importCharacter(sourcePath: string): Promise<MutationResult> {
  return mutationResultSchema.parse(
    await invoke("import_character", { sourcePath }),
  );
}

export async function reloadCharacter(
  id: string,
  sourcePath: string,
  confirmVersion: boolean,
): Promise<MutationResult> {
  return mutationResultSchema.parse(
    await invoke("reload_character", { id, sourcePath, confirmVersion }),
  );
}

export async function removeCharacter(id: string): Promise<MutationResult> {
  return mutationResultSchema.parse(await invoke("remove_character", { id }));
}

export async function setCharacterEnabled(
  id: string,
  enabled: boolean,
): Promise<CharacterInventory> {
  return characterInventorySchema.parse(
    await invoke("set_character_enabled", { id, enabled }),
  );
}

export async function selectCharacter(id: string): Promise<CharacterInventory> {
  return characterInventorySchema.parse(await invoke("select_character", { id }));
}

export function revealCharacter(id: string) {
  return invoke("reveal_character", { id });
}

export function openPackageFormatDocs() {
  return invoke("open_package_format_docs");
}

const recentVisitSchema = z.object({
  atUtcMs: z.number().int(),
  trigger: z.string().min(1),
  outcome: z.enum(["presented", "missed", "dropped", "merged", "silenced", "replaced"]),
  reason: z.string(),
});

export type RecentVisit = z.infer<typeof recentVisitSchema>;

export async function loadRecentVisits(): Promise<RecentVisit[]> {
  return z.array(recentVisitSchema).parse(await invoke("get_recent_visits"));
}

export function exportDiagnosticLog(): Promise<string> {
  return invoke("export_diagnostic_log");
}

export function openAlphaNotes() {
  return invoke("open_alpha_notes");
}
