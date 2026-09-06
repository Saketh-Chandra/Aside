import { invoke } from "@tauri-apps/api/core";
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
