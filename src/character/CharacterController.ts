import { assertAnimationMapping, type CharacterManifest } from "./manifest";
import type { SceneDirection } from "../scene/types";
import type { AppearanceRenderer } from "../three/AppearanceRenderer";

export class CharacterController {
  private manifest: CharacterManifest | null = null;

  constructor(private readonly renderer: AppearanceRenderer) {}

  async load(manifest: CharacterManifest, signal: AbortSignal): Promise<void> {
    const clipNames = await this.renderer.loadModel(manifest.modelUrl, signal);
    assertAnimationMapping(manifest, clipNames);
    this.manifest = manifest;
  }

  async enter(
    direction: SceneDirection,
    durationMs: number,
    signal: AbortSignal,
  ): Promise<void> {
    const from = direction === "right" ? 2.8 : -2.8;
    this.renderer.setOffsetX(from);
    this.renderer.play(this.clip("walk"), true);
    await this.renderer.animateOffsetX(0, durationMs, signal);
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
    const to = direction === "right" ? 2.8 : -2.8;
    this.renderer.play(this.clip("walk"), true);
    await this.renderer.animateOffsetX(to, durationMs, signal);
  }

  private clip(action: keyof CharacterManifest["animations"]): string {
    const manifest = this.manifest;
    if (!manifest) {
      throw new Error("Character is not loaded.");
    }

    return manifest.animations[action];
  }
}
