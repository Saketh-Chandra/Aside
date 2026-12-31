import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { z } from "zod";
import { LINE_CATALOG_KEYS } from "../scene/lines";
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

const displayWorkAreaSchema = z.object({
  x: z.number().int(),
  y: z.number().int(),
  width: z.number().int().nonnegative(),
  height: z.number().int().nonnegative(),
});

const displayInfoSchema = z.object({
  index: z.number().int().positive(),
  key: z.string().min(1),
  name: z.string().min(1),
  label: z.string().min(1),
  isPrimary: z.boolean(),
  x: z.number().int(),
  y: z.number().int(),
  width: z.number().int().nonnegative(),
  height: z.number().int().nonnegative(),
  workArea: displayWorkAreaSchema,
  scaleFactor: z.number().positive(),
  scalePercent: z.number().int().positive(),
});

export type DisplayInfo = z.infer<typeof displayInfoSchema>;

export async function loadDisplays(): Promise<DisplayInfo[]> {
  return z.array(displayInfoSchema).parse(await invoke("get_displays"));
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

export function reportOnboardingReady() {
  return invoke("onboarding_ready");
}

export function openOnboarding() {
  return invoke("open_onboarding");
}

export function openSettingsWindow() {
  return invoke("open_settings_window");
}

export async function completeOnboarding(): Promise<Settings> {
  return settingsSchema.parse(await invoke("complete_onboarding"));
}

export function triggerTestAppearance(): Promise<void> {
  return invoke("trigger_test_appearance");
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
  id: z.string().min(1),
  key: z.enum(LINE_CATALOG_KEYS),
  text: z.string().min(1),
  longWork: z.boolean().optional().default(false),
});

export type CatalogLine = z.infer<typeof catalogLineSchema>;

export async function loadLineCatalogAdditions(): Promise<CatalogLine[]> {
  return z.array(catalogLineSchema).parse(await invoke("get_line_catalog_additions"));
}

export async function addLineCatalogSentence(input: {
  key: (typeof LINE_CATALOG_KEYS)[number];
  text: string;
  longWork: boolean;
}): Promise<CatalogLine> {
  return catalogLineSchema.parse(await invoke("add_line_catalog_sentence", input));
}

export async function updateLineCatalogSentence(input: {
  id: string;
  key: (typeof LINE_CATALOG_KEYS)[number];
  text: string;
  longWork: boolean;
}): Promise<CatalogLine> {
  return catalogLineSchema.parse(await invoke("update_line_catalog_sentence", input));
}

export async function removeLineCatalogSentence(id: string): Promise<CatalogLine> {
  return catalogLineSchema.parse(await invoke("remove_line_catalog_sentence", { id }));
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
  label: z.string().optional(),
});

export type RecentVisit = z.infer<typeof recentVisitSchema>;

const visitCountsSchema = z.object({
  all: z.number().int().nonnegative(),
  presented: z.number().int().nonnegative(),
  missed: z.number().int().nonnegative(),
  dropped: z.number().int().nonnegative(),
  merged: z.number().int().nonnegative(),
  silenced: z.number().int().nonnegative(),
  replaced: z.number().int().nonnegative(),
});

const recentVisitsPageSchema = z.object({
  items: z.array(recentVisitSchema),
  total: z.number().int().nonnegative(),
  offset: z.number().int().nonnegative(),
  limit: z.number().int().positive(),
  counts: visitCountsSchema,
});

export type VisitCounts = z.infer<typeof visitCountsSchema>;
export type RecentVisitsPage = z.infer<typeof recentVisitsPageSchema>;

export async function loadRecentVisits(): Promise<RecentVisit[]> {
  return z.array(recentVisitSchema).parse(await invoke("get_recent_visits"));
}

export async function loadRecentVisitsPage(options: {
  outcome?: RecentVisit["outcome"] | null;
  offset: number;
  limit: number;
}): Promise<RecentVisitsPage> {
  return recentVisitsPageSchema.parse(
    await invoke("get_recent_visits_page", {
      outcome: options.outcome ?? null,
      offset: options.offset,
      limit: options.limit,
    }),
  );
}

const personalRepeatSchema = z.object({
  kind: z.enum(["once", "daily", "weekdays", "weekly"]),
  date: z.string().optional(),
  days: z.array(z.string()).optional().default([]),
});

const personalReminderSchema = z.object({
  id: z.string().min(1),
  text: z.string().min(1),
  enabled: z.boolean(),
  showDuringWork: z.boolean(),
  hour: z.number().int().min(0).max(23),
  minute: z.number().int().min(0).max(59),
  repeat: personalRepeatSchema,
  summary: z.string().min(1),
});

export type PersonalReminder = z.infer<typeof personalReminderSchema>;

export type PersonalReminderInput = {
  text: string;
  hour: number;
  minute: number;
  repeat: {
    kind: "once" | "daily" | "weekdays" | "weekly";
    date?: string;
    days?: string[];
  };
  showDuringWork: boolean;
  enabled: boolean;
};

export async function listPersonalReminders(): Promise<PersonalReminder[]> {
  return z.array(personalReminderSchema).parse(await invoke("list_personal_reminders"));
}

export async function addPersonalReminder(
  input: PersonalReminderInput,
): Promise<PersonalReminder> {
  return personalReminderSchema.parse(await invoke("add_personal_reminder", { input }));
}

export async function updatePersonalReminder(
  id: string,
  input: PersonalReminderInput,
): Promise<PersonalReminder> {
  return personalReminderSchema.parse(
    await invoke("update_personal_reminder", { id, input }),
  );
}

export async function setPersonalReminderEnabled(
  id: string,
  enabled: boolean,
): Promise<PersonalReminder> {
  return personalReminderSchema.parse(
    await invoke("set_personal_reminder_enabled", { id, enabled }),
  );
}

export async function removePersonalReminder(id: string): Promise<PersonalReminder> {
  return personalReminderSchema.parse(await invoke("remove_personal_reminder", { id }));
}

export const HARNESS_IDS = ["cursor", "claude", "codex"] as const;
export type HarnessId = (typeof HARNESS_IDS)[number];

const skillStatusSchema = z.object({
  harness: z.enum(HARNESS_IDS),
  path: z.string().min(1),
  installed: z.boolean(),
});

export type SkillStatus = z.infer<typeof skillStatusSchema>;

export async function loadSkillStatus(): Promise<SkillStatus[]> {
  return z.array(skillStatusSchema).parse(await invoke("get_skill_status"));
}

export async function installAsideSkill(harness: HarnessId): Promise<SkillStatus> {
  return skillStatusSchema.parse(await invoke("install_aside_skill", { harness }));
}

const cliStatusSchema = z.object({
  platform: z.enum(["windows", "macos", "other"]),
  targetPath: z.string(),
  exePath: z.string(),
  installed: z.boolean(),
  detail: z.string(),
});

export type CliStatus = z.infer<typeof cliStatusSchema>;

export async function loadCliStatus(): Promise<CliStatus> {
  return cliStatusSchema.parse(await invoke("get_cli_status"));
}

export async function installAsideCli(): Promise<CliStatus> {
  return cliStatusSchema.parse(await invoke("install_aside_cli"));
}

export function exportDiagnosticLog(): Promise<string> {
  return invoke("export_diagnostic_log");
}

export function openReleaseNotes() {
  return invoke("open_release_notes");
}

export type AboutLinkKind =
  | "repository"
  | "issues"
  | "security"
  | "license"
  | "release_notes";

export function openAboutLink(kind: AboutLinkKind) {
  return invoke("open_about_link", { kind });
}

const autostartStatusSchema = z.object({
  supported: z.boolean(),
  enabled: z.boolean(),
  detail: z.string(),
});

export type AutostartStatus = z.infer<typeof autostartStatusSchema>;

export async function loadAutostartStatus(): Promise<AutostartStatus> {
  return autostartStatusSchema.parse(await invoke("get_autostart_status"));
}

export async function setAutostartEnabled(enabled: boolean): Promise<AutostartStatus> {
  return autostartStatusSchema.parse(
    await invoke("set_autostart_enabled", { enabled }),
  );
}
