import {
  resolveClip,
  type CharacterManifest,
} from "./manifest";
import type { SceneDirection } from "../scene/types";
import { nextPaint } from "../scene/wait";
import type { AppearanceRenderer } from "../three/AppearanceRenderer";

const ENTER_FROM_X = 2.8;
const REST_X = 1.2;

function offsetX(direction: SceneDirection, atEdge: boolean): number {
  const magnitude = atEdge ? ENTER_FROM_X : REST_X;
  return direction === "right" ? magnitude : -magnitude;
}

export class CharacterController {
  private idleClip: string | null = null;
  private talkClip: string | null = null;
  private walkClip: string | null = null;

  constructor(private readonly renderer: AppearanceRenderer) {}

  async load(manifest: CharacterManifest, signal: AbortSignal): Promise<void> {
    const clipNames = await this.renderer.loadModel(
      manifest.modelUrl,
      signal,
      manifest.presentation,
    );
    this.idleClip = resolveClip(manifest, "idle", clipNames);
    this.talkClip = resolveClip(manifest, "talk", clipNames);
    this.walkClip = manifest.animations.walk
      ? resolveClip(manifest, "walk", clipNames)
      : null;
  }

  async appear(direction: SceneDirection, _signal: AbortSignal): Promise<void> {
    this.renderer.setOffsetX(offsetX(direction, false));
    this.renderer.pose(this.clip("idle"));
  }

  async enter(
    direction: SceneDirection,
    plays: number,
    signal: AbortSignal,
  ): Promise<void> {
    this.renderer.setOffsetX(offsetX(direction, true));
    await this.renderer.playPlays(
      this.requiredWalk(),
      plays,
      signal,
      offsetX(direction, false),
    );
  }

  async land(signal: AbortSignal): Promise<void> {
    this.renderer.pose(this.clip("idle"));
    await nextPaint(signal);
  }

  async rest(plays: number, signal: AbortSignal): Promise<void> {
    await this.renderer.playPlays(this.clip("idle"), plays, signal);
  }

  async speak(plays: number, signal: AbortSignal): Promise<void> {
    await this.renderer.playPlays(this.clip("talk"), plays, signal);
  }

  async exit(
    direction: SceneDirection,
    plays: number,
    signal: AbortSignal,
  ): Promise<void> {
    await this.renderer.playPlays(
      this.requiredWalk(),
      plays,
      signal,
      offsetX(direction, true),
    );
  }

  private requiredWalk(): string {
    const walk = this.walkClip;
    if (!walk) {
      throw new Error("walk-on requires a walk Clip.");
    }
    return walk;
  }

  private clip(action: "idle" | "talk"): string {
    const resolved = action === "idle" ? this.idleClip : this.talkClip;
    if (!resolved) {
      throw new Error("Character is not loaded.");
    }

    return resolved;
  }
}
