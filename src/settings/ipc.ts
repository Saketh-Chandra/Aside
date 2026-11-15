import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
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

export function exportDiagnosticLog(): Promise<string> {
  return invoke("export_diagnostic_log");
}

export function openAlphaNotes() {
  return invoke("open_alpha_notes");
}
