import {
  resolveClip,
  type ActionName,
  type CharacterManifest,
} from "./manifest";
import type { SceneDirection } from "../scene/types";
import type { AppearanceRenderer } from "../three/AppearanceRenderer";

const ENTER_FROM_X = 2.8;
const REST_X = 1.2;

function offsetX(direction: SceneDirection, atEdge: boolean): number {
  const magnitude = atEdge ? ENTER_FROM_X : REST_X;
  return direction === "right" ? magnitude : -magnitude;
}

export class CharacterController {
  private resolved: Record<ActionName, string> | null = null;

  constructor(private readonly renderer: AppearanceRenderer) {}

  async load(manifest: CharacterManifest, signal: AbortSignal): Promise<void> {
    const clipNames = await this.renderer.loadModel(
      manifest.modelUrl,
      signal,
      manifest.presentation,
    );
    this.resolved = {
      idle: resolveClip(manifest, "idle", clipNames),
      walk: resolveClip(manifest, "walk", clipNames),
      talk: resolveClip(manifest, "talk", clipNames),
    };
  }

  async enter(
    direction: SceneDirection,
    durationMs: number,
    signal: AbortSignal,
  ): Promise<void> {
    this.renderer.setOffsetX(offsetX(direction, true));
    this.renderer.play(this.clip("walk"), true);
    await this.renderer.animateOffsetX(offsetX(direction, false), durationMs, signal);
    this.renderer.play(this.clip("idle"), true);
  }

  talk(): void {
    this.renderer.play(this.clip("talk"), false);
  }

  async exit(
    direction: SceneDirection,
    durationMs: number,
    signal: AbortSignal,
  ): Promise<void> {
    this.renderer.play(this.clip("walk"), true);
    await this.renderer.animateOffsetX(offsetX(direction, true), durationMs, signal);
  }

  private clip(action: ActionName): string {
    const resolved = this.resolved;
    if (!resolved) {
      throw new Error("Character is not loaded.");
    }

    return resolved[action];
  }
}
