import { describe, expect, test } from "bun:test";
import { packageFromData } from "../character/manifest";
import { lineFor, sceneFor } from "./selectScene";

const fox = packageFromData(
  await Bun.file("public/characters/fox/manifest.json").json(),
  "fox",
);
const scout = packageFromData(
  await Bun.file("public/characters/scout/manifest.json").json(),
  "scout",
);
const customBot = packageFromData(
  {
    format: 1,
    id: "custom-bot",
    displayName: "Custom Bot",
    version: "0.1.0",
    model: "character.glb",
    visit: ["walk-on"],
    animations: { idle: "Idle", walk: "Walk", talk: "Talk" },
    plays: { talk: 1, walk: 1 },
    dialogue: { testAppearance: ["Checking the edge."] },
  },
  "custom-bot",
);

describe("sceneFor", () => {
  test("uses the Package testAppearance line for a tray trigger", () => {
    const scene = sceneFor("tray.test", fox, "right");
    expect(
      scene.some(
        (action) => action.type === "speak" && action.text === "Just checking in.",
      ),
    ).toBe(true);

    const scoutScene = sceneFor("tray.test", scout, "right");
    expect(
      scoutScene.some(
        (action) =>
          action.type === "speak" &&
          action.text === "Checking the edge. That's the visit.",
      ),
    ).toBe(true);

    const customScene = sceneFor("tray.test", customBot, "right");
    expect(
      customScene.some(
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
    expect(lineFor(customBot, "workComplete")).toBe(
      "Work is done. Time for a break.",
    );
  });

  test("uses catalog water and take-a-break lines when the Package has none", () => {
    expect(
      sceneFor("reminder.water", fox, "right").some(
        (action) =>
          action.type === "speak" && action.text === "There's water if you want it.",
      ),
    ).toBe(true);
    expect(
      sceneFor("reminder.take_break", fox, "right").some(
        (action) =>
          action.type === "speak" &&
          action.text === "You've been at this a while. Step away.",
      ),
    ).toBe(true);
  });

  test("uses a Personal reminder opener from the Line catalog", () => {
    expect(
      sceneFor("reminder.personal", fox, "right", {
        reminder: { text: "Call mom", due: "3:00 PM", late: false },
      }).some(
        (action) =>
          action.type === "speak" && action.text === "Psst, one thing:",
      ),
    ).toBe(true);
  });

  test("a Personal reminder visit speaks the framing line, then the person's text", () => {
    const scene = sceneFor("reminder.personal", fox, "right", {
      reminder: { text: "Call mom", due: "3:00 PM", late: false },
    });
    expect(scene.filter((action) => action.type === "speak")).toEqual([
      { type: "speak", text: "Psst, one thing:", plays: 1 },
      { type: "speak", text: "Call mom", plays: 1 },
    ]);
  });

  test("a late Personal reminder adds the due time on the person's text only", () => {
    const scene = sceneFor("reminder.personal", fox, "right", {
      reminder: { text: "Call mom", due: "3:00 PM", late: true },
    });
    expect(scene.filter((action) => action.type === "speak")).toEqual([
      { type: "speak", text: "Psst, one thing:", plays: 1 },
      { type: "speak", text: "Call mom (due 3:00 PM)", plays: 1 },
    ]);
  });

  test("each Personal reminder beat uses the Character's full talk Play count", () => {
    const paced = packageFromData(
      {
        format: 1,
        id: "paced-bot",
        displayName: "Paced Bot",
        version: "0.1.0",
        model: "character.glb",
        visit: ["walk-on"],
        animations: { idle: "Idle", walk: "Walk", talk: "Talk" },
        plays: { talk: 2, walk: 2, idle: 1 },
        dialogue: { testAppearance: ["One line covers both Plays."] },
      },
      "paced-bot",
      "/characters/paced-bot/character.glb",
    );
    expect(
      sceneFor("reminder.personal", paced, "right", {
        reminder: { text: "Call mom", due: "3:00 PM", late: false },
      }).filter((action) => action.type === "speak"),
    ).toEqual([
      { type: "speak", text: "Psst, one thing:", plays: 2 },
      { type: "speak", text: "Call mom", plays: 2 },
    ]);
  });

  test("other Triggers stay one speak line", () => {
    expect(
      sceneFor("reminder.water", fox, "right").filter(
        (action) => action.type === "speak",
      ),
    ).toHaveLength(1);
    expect(
      sceneFor("tray.test", fox, "right").filter((action) => action.type === "speak"),
    ).toHaveLength(1);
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
      { type: "enter", direction: "left", plays: 1 },
      { type: "exit", direction: "left", plays: 1 },
    ]);

    const right = sceneFor("tray.test", fox, "bottomRight");
    expect(
      right.filter((action) => action.type === "enter" || action.type === "exit"),
    ).toEqual([
      { type: "enter", direction: "right", plays: 1 },
      { type: "exit", direction: "right", plays: 1 },
    ]);
  });

  test("a visit with default plays lands on one idle frame and speaks for one Play", () => {
    expect(sceneFor("tray.test", fox, "right").map((action) => action.type)).toEqual([
      "enter",
      "land",
      "speak",
      "exit",
    ]);
    const spoken = sceneFor("tray.test", fox, "right").find((action) => action.type === "speak");
    expect(spoken).toMatchObject({ plays: 1 });
  });

  test("an in-place Character appears and speaks without traveling", () => {
    const still = packageFromData(
      {
        format: 1,
        id: "still-bot",
        displayName: "Still Bot",
        version: "0.1.0",
        model: "character.glb",
        visit: ["in-place"],
        animations: { idle: "Idle", talk: "Talk" },
        plays: { talk: 1 },
        dialogue: { testAppearance: ["I am already here."] },
      },
      "still-bot",
      "/characters/still-bot/character.glb",
    );
    expect(sceneFor("tray.test", still, "bottomRight")).toEqual([
      { type: "appear", direction: "right" },
      { type: "land" },
      { type: "speak", text: "I am already here.", plays: 1 },
    ]);
  });

  test("waits for the recorded Plays and keeps one line for the whole talk step", () => {
    const paced = packageFromData(
      {
        format: 1,
        id: "paced-bot",
        displayName: "Paced Bot",
        version: "0.1.0",
        model: "character.glb",
        visit: ["walk-on"],
        animations: { idle: "Idle", walk: "Walk", talk: "Talk" },
        plays: { talk: 2, walk: 2, idle: 1 },
        dialogue: { testAppearance: ["One line covers both Plays."] },
      },
      "paced-bot",
      "/characters/paced-bot/character.glb",
    );
    expect(sceneFor("tray.test", paced, "right")).toEqual([
      { type: "enter", direction: "right", plays: 2 },
      { type: "rest", plays: 1 },
      { type: "speak", text: "One line covers both Plays.", plays: 2 },
      { type: "exit", direction: "right", plays: 2 },
    ]);
  });

  test("an in-place visit ignores the entrance count", () => {
    const still = packageFromData(
      {
        format: 1,
        id: "still-paced",
        displayName: "Still Paced",
        version: "0.1.0",
        model: "character.glb",
        visit: ["in-place"],
        animations: { idle: "Idle", talk: "Talk" },
        plays: { talk: 3, idle: 2 },
        dialogue: { testAppearance: ["Already here."] },
      },
      "still-paced",
      "/characters/still-paced/character.glb",
    );
    expect(sceneFor("tray.test", still, "left")).toEqual([
      { type: "appear", direction: "left" },
      { type: "rest", plays: 2 },
      { type: "speak", text: "Already here.", plays: 3 },
    ]);
  });
});
