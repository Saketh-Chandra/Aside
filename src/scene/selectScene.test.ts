import { describe, expect, test } from "bun:test";
import { packageFromData } from "../character/manifest";
import { lineFor, sceneFor } from "./selectScene";

const fox = packageFromData(
  await Bun.file("public/characters/fox/manifest.json").json(),
  "fox",
);
const spider = packageFromData(
  await Bun.file("public/characters/spider-man/manifest.json").json(),
  "spider-man",
);

describe("sceneFor", () => {
  test("uses the Package testAppearance line for a tray trigger", () => {
    const scene = sceneFor("tray.test", fox, "right");
    expect(
      scene.some(
        (action) => action.type === "speak" && action.text === "Just checking in.",
      ),
    ).toBe(true);

    const spiderScene = sceneFor("tray.test", spider, "right");
    expect(
      spiderScene.some(
        (action) =>
          action.type === "speak" && action.text === "Checking the edge.",
      ),
    ).toBe(true);
  });

  test("uses a work-completed visit for the Pomodoro work trigger", () => {
    const scene = sceneFor("pomodoro.work_completed", fox, "right");
    expect(
      scene.some(
        (action) => action.type === "speak" && action.text.includes("Work is done"),
      ),
    ).toBe(true);
  });

  test("uses a Scene default when the Package omits a line", () => {
    expect(lineFor(fox, "aside")).toBe("Just a little aside.");
    expect(lineFor(spider, "workComplete")).toBe(
      "Work is done. Time for a break.",
    );
  });

  test("uses a quiet aside for a random visit", () => {
    const scene = sceneFor("random.appearance", fox, "right");
    expect(
      scene.some(
        (action) => action.type === "speak" && action.text === "Just a little aside.",
      ),
    ).toBe(true);
  });

  test("enters and exits toward the stage", () => {
    const left = sceneFor("random.appearance", fox, "bottomLeft");
    expect(
      left.filter((action) => action.type === "enter" || action.type === "exit"),
    ).toEqual([
      { type: "enter", direction: "left", durationMs: 1_200 },
      { type: "exit", direction: "left", durationMs: 1_000 },
    ]);

    const right = sceneFor("tray.test", fox, "bottomRight");
    expect(
      right.filter((action) => action.type === "enter" || action.type === "exit"),
    ).toEqual([
      { type: "enter", direction: "right", durationMs: 1_200 },
      { type: "exit", direction: "right", durationMs: 1_000 },
    ]);
  });
});
