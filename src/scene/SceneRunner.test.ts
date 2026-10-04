import { describe, expect, test } from "bun:test";
import { runScene } from "./SceneRunner";
import type { SceneAction, SceneCharacter } from "./types";
import { wait } from "./wait";

function createRecordingCharacter(log: string[]): SceneCharacter {
  return {
    async appear(direction, signal) {
      log.push(`appear:${direction}`);
      await wait(1, signal);
    },
    async enter(direction, durationMs, signal) {
      log.push(`enter:${direction}`);
      await wait(durationMs, signal);
    },
    async speak(text, durationMs, signal) {
      log.push(`speak:${text}`);
      await wait(durationMs, signal);
    },
    async exit(direction, durationMs, signal) {
      log.push(`exit:${direction}`);
      await wait(durationMs, signal);
    },
  };
}

const scene: SceneAction[] = [
  { type: "enter", direction: "right", durationMs: 20 },
  { type: "speak", text: "Just checking in.", durationMs: 40 },
  { type: "exit", direction: "right", durationMs: 20 },
];

describe("scene runner", () => {
  test("runs enter, speak, and exit in order", async () => {
    const log: string[] = [];
    await runScene(scene, createRecordingCharacter(log), new AbortController().signal);
    expect(log).toEqual([
      "enter:right",
      "speak:Just checking in.",
      "exit:right",
    ]);
  });

  test("stops later actions when cancelled during playback", async () => {
    const log: string[] = [];
    const abort = new AbortController();
    const character = createRecordingCharacter(log);
    const originalSpeak = character.speak.bind(character);
    character.speak = async (text, durationMs, signal) => {
      abort.abort();
      await originalSpeak(text, durationMs, signal);
    };

    await expect(runScene(scene, character, abort.signal)).rejects.toMatchObject({
      name: "AbortError",
    });
    expect(log).toEqual(["enter:right", "speak:Just checking in."]);
  });

  test("runs appear then speak for an in-place visit", async () => {
    const log: string[] = [];
    await runScene(
      [
        { type: "appear", direction: "left" },
        { type: "speak", text: "Already here.", durationMs: 20 },
      ],
      createRecordingCharacter(log),
      new AbortController().signal,
    );
    expect(log).toEqual(["appear:left", "speak:Already here."]);
  });
});
