import { useEffect, useRef, type RefObject } from "react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { appearanceCancelSchema, appearanceStartSchema } from "./events";
import {
  reportAppearanceCancelled,
  reportAppearanceCompleted,
  reportAppearanceFailed,
  reportFirstFrame,
  reportOverlayReady,
} from "./ipc";
import { useAppearanceStore } from "./store";
import { CharacterController } from "../character/CharacterController";
import { loadPackage, manifestFromPreview } from "../character/loadPackage";
import { runScene } from "../scene/SceneRunner";
import { sceneFor, dialogueKeyFor } from "../scene/selectScene";
import { getLineCatalogAdditions } from "../settings/ipc";
import { mergeCatalog, personalReminderBubble, type LineCatalogKey } from "../scene/lines";
import { isAbortError } from "../scene/wait";
import { AppearanceRenderer } from "../three/AppearanceRenderer";

export function useAppearanceRuntime(
  canvasRef: RefObject<HTMLCanvasElement | null>,
) {
  const rendererRef = useRef<AppearanceRenderer | null>(null);
  const controllerRef = useRef<CharacterController | null>(null);
  const abortRef = useRef<AbortController | null>(null);
  const appearanceIdRef = useRef<string | null>(null);
  const lastLineRef = useRef<Partial<Record<LineCatalogKey, string>>>({});

  useEffect(() => {
    return () => {
      abortRef.current?.abort();
      rendererRef.current?.dispose();
      rendererRef.current = null;
      controllerRef.current = null;
    };
  }, []);

  useEffect(() => {
    let cleaned = false;
    const unlistens: Array<() => void> = [];

    async function setup() {
      const startUnlisten = await listen("appearance://start", (event) => {
        void startAppearance(event.payload);
      });
      if (cleaned) {
        startUnlisten();
        return;
      }
      unlistens.push(startUnlisten);

      const cancelUnlisten = await listen("appearance://cancel", (event) => {
        cancelAppearance(event.payload);
      });
      if (cleaned) {
        cancelUnlisten();
        return;
      }
      unlistens.push(cancelUnlisten);

      try {
        await reportOverlayReady();
      } catch (error) {
        console.error("Failed to signal overlay ready.", error);
      }
    }

    async function startAppearance(payload: unknown) {
      const parsed = appearanceStartSchema.safeParse(payload);
      if (!parsed.success) {
        console.error("Ignored invalid appearance start payload.", parsed.error);
        return;
      }

      const { appearanceId, characterId, trigger, stage } = parsed.data;
      abortRef.current?.abort();
      const abort = new AbortController();
      abortRef.current = abort;
      appearanceIdRef.current = appearanceId;
      useAppearanceStore.getState().begin(appearanceId);

      const canvas = canvasRef.current;
      if (!canvas) {
        await finish(appearanceId, "failed", "The scene is not ready.");
        return;
      }

      const renderer =
        rendererRef.current ??
        (rendererRef.current = new AppearanceRenderer(canvas));
      const controller =
        controllerRef.current ??
        (controllerRef.current = new CharacterController(renderer));

      try {
        renderer.armFirstCharacterFrame(() => {
          const id = appearanceIdRef.current;
          if (!id) {
            return;
          }
          void reportFirstFrame(id).catch((error) => {
            console.error("Failed to report the first Appearance frame.", error);
          });
        });
        renderer.startLoop();
        const manifest = parsed.data.preview
          ? manifestFromPreview(
              parsed.data.preview,
              convertFileSrc(parsed.data.preview.modelPath),
            )
          : await loadPackage(characterId, abort.signal);
        await controller.load(manifest, abort.signal);
        const additions = await getLineCatalogAdditions().catch(() => []);
        const key = dialogueKeyFor(trigger);
        const scene = sceneFor(trigger, manifest, stage, {
          longWork: parsed.data.longWork,
          avoid: lastLineRef.current[key] ?? null,
          random: Math.random,
          catalog: mergeCatalog(additions),
        });
        const spoken = scene.find((action) => action.type === "speak");
        if (spoken?.type === "speak") {
          lastLineRef.current[key] = spoken.text;
        }
        const bubble =
          parsed.data.reminder && trigger === "reminder.personal"
            ? personalReminderBubble(
                parsed.data.reminder.text,
                parsed.data.reminder.due,
                parsed.data.reminder.late,
              )
            : null;
        useAppearanceStore.getState().setPhase("playing");
        useAppearanceStore.getState().setStatus("A character stepped into the scene.");
        await runScene(
          scene,
          {
            appear: (direction, signal) => controller.appear(direction, signal),
            enter: (direction, plays, signal) =>
              controller.enter(direction, plays, signal),
            land: (signal) => controller.land(signal),
            rest: (plays, signal) => controller.rest(plays, signal),
            speak: (text, plays, signal) =>
              speak(controller, bubble ?? text, plays, signal),
            exit: (direction, plays, signal) =>
              controller.exit(direction, plays, signal),
          },
          abort.signal,
        );

        renderer.stop();
        if (abort.signal.aborted) {
          await finish(appearanceId, "cancelled");
          return;
        }

        await finish(appearanceId, "completed");
      } catch (error) {
        renderer.stop();
        if (isAbortError(error) || abort.signal.aborted) {
          await finish(appearanceId, "cancelled");
          return;
        }

        await finish(
          appearanceId,
          "failed",
          error instanceof Error ? error.message : String(error),
        );
      }
    }

    function cancelAppearance(payload: unknown) {
      const parsed = appearanceCancelSchema.safeParse(payload);
      if (!parsed.success) {
        console.error("Ignored invalid appearance cancel payload.", parsed.error);
        return;
      }

      if (appearanceIdRef.current !== parsed.data.appearanceId) {
        return;
      }

      abortRef.current?.abort();
      rendererRef.current?.stop();
    }

    async function finish(
      appearanceId: string,
      outcome: "completed" | "cancelled" | "failed",
      message?: string,
    ) {
      if (appearanceIdRef.current !== appearanceId) {
        return;
      }

      appearanceIdRef.current = null;
      useAppearanceStore.getState().reset();

      try {
        if (outcome === "completed") {
          await reportAppearanceCompleted(appearanceId);
          return;
        }

        if (outcome === "cancelled") {
          await reportAppearanceCancelled(appearanceId);
          return;
        }

        await reportAppearanceFailed(appearanceId, message ?? "Appearance failed.");
      } catch (error) {
        console.error("Failed to report appearance outcome.", error);
      }
    }

    void setup();

    return () => {
      cleaned = true;
      unlistens.forEach((unlisten) => unlisten());
    };
  }, [canvasRef]);
}

async function speak(
  controller: CharacterController,
  text: string,
  plays: number,
  signal: AbortSignal,
) {
  const store = useAppearanceStore.getState();
  store.setDialogue(text);

  try {
    await controller.speak(plays, signal);
  } finally {
    if (!signal.aborted) {
      store.setDialogue(null);
    }
  }
}
