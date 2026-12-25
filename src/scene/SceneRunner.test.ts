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
    async enter(direction, plays, signal) {
      log.push(`enter:${direction}:${plays}`);
      await wait(plays, signal);
    },
    async land(signal) {
      log.push("land");
      await wait(1, signal);
    },
    async rest(plays, signal) {
      log.push(`rest:${plays}`);
      await wait(plays, signal);
    },
    async speak(text, plays, signal) {
      log.push(`speak:${text}:${plays}`);
      await wait(plays, signal);
    },
    async exit(direction, plays, signal) {
      log.push(`exit:${direction}:${plays}`);
      await wait(plays, signal);
    },
  };
}

const scene: SceneAction[] = [
  { type: "enter", direction: "right", plays: 1 },
  { type: "land" },
  { type: "speak", text: "Just checking in.", plays: 1 },
  { type: "exit", direction: "right", plays: 1 },
];

describe("scene runner", () => {
  test("runs enter, land, speak, and exit in order", async () => {
    const log: string[] = [];
    await runScene(scene, createRecordingCharacter(log), new AbortController().signal);
    expect(log).toEqual([
      "enter:right:1",
      "land",
      "speak:Just checking in.:1",
      "exit:right:1",
    ]);
  });

  test("stops later actions when cancelled during playback", async () => {
    const log: string[] = [];
    const abort = new AbortController();
    const character = createRecordingCharacter(log);
    const originalSpeak = character.speak.bind(character);
    character.speak = async (text, plays, signal) => {
      abort.abort();
      await originalSpeak(text, plays, signal);
    };

    await expect(runScene(scene, character, abort.signal)).rejects.toMatchObject({
      name: "AbortError",
    });
    expect(log).toEqual(["enter:right:1", "land", "speak:Just checking in.:1"]);
  });

  test("runs appear, land, then speak for an in-place visit", async () => {
    const log: string[] = [];
    await runScene(
      [
        { type: "appear", direction: "left" },
        { type: "land" },
        { type: "speak", text: "Already here.", plays: 1 },
      ],
      createRecordingCharacter(log),
      new AbortController().signal,
    );
    expect(log).toEqual(["appear:left", "land", "speak:Already here.:1"]);
  });

  test("runs two speak actions in order", async () => {
    const log: string[] = [];
    await runScene(
      [
        { type: "enter", direction: "right", plays: 1 },
        { type: "land" },
        { type: "speak", text: "Psst, one thing:", plays: 1 },
        { type: "speak", text: "Call mom", plays: 1 },
        { type: "exit", direction: "right", plays: 1 },
      ],
      createRecordingCharacter(log),
      new AbortController().signal,
    );
    expect(log).toEqual([
      "enter:right:1",
      "land",
      "speak:Psst, one thing::1",
      "speak:Call mom:1",
      "exit:right:1",
    ]);
  });

  test("holds the idle Clip before the line when a rest count is set", async () => {
    const log: string[] = [];
    await runScene(
      [
        { type: "enter", direction: "right", plays: 1 },
        { type: "rest", plays: 2 },
        { type: "speak", text: "After the rest.", plays: 2 },
        { type: "exit", direction: "right", plays: 1 },
      ],
      createRecordingCharacter(log),
      new AbortController().signal,
    );
    expect(log).toEqual([
      "enter:right:1",
      "rest:2",
      "speak:After the rest.:2",
      "exit:right:1",
    ]);
  });
});
