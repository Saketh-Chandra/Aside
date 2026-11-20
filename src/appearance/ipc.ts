import { invoke } from "@tauri-apps/api/core";

export function reportOverlayReady() {
  return invoke("overlay_ready");
}

export function reportFirstFrame(appearanceId: string) {
  return invoke("appearance_frame_presented", { appearanceId });
}

export function reportAppearanceCompleted(appearanceId: string) {
  return invoke("appearance_completed", { appearanceId });
}

export function reportAppearanceCancelled(appearanceId: string) {
  return invoke("appearance_cancelled", { appearanceId });
}

export function reportAppearanceFailed(appearanceId: string, message: string) {
  return invoke("appearance_failed", { appearanceId, message });
}
