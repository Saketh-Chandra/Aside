import { describe, expect, test } from "bun:test";
import { packageFromData } from "../character/manifest";
import {
  chooseLine,
  lineForVisit,
  LINE_CATALOG,
  mergeCatalog,
  personalReminderBubble,
} from "./lines";

const quiet = packageFromData(
  {
    format: 1,
    id: "quiet-bot",
    displayName: "Quiet Bot",
    version: "0.1.0",
    model: "character.glb",
    visit: ["in-place"],
    animations: { idle: "Idle", talk: "Idle" },
    plays: { talk: 1 },
  },
  "quiet-bot",
  "/characters/quiet-bot/character.glb",
);

const voiced = packageFromData(
  {
    format: 1,
    id: "voiced-bot",
    displayName: "Voiced Bot",
    version: "0.1.0",
    model: "character.glb",
    visit: ["in-place"],
    animations: { idle: "Idle", talk: "Idle" },
    plays: { talk: 1 },
    dialogue: {
      workComplete: ["Ordinary one.", "Ordinary two."],
      aside: { lines: ["Own aside."] },
    },
  },
  "voiced-bot",
  "/characters/voiced-bot/character.glb",
);

describe("line catalog", () => {
  test("a character with no dialogue for the trigger uses the catalog", () => {
    expect(lineForVisit(quiet, "aside")).toBe(LINE_CATALOG.aside.lines[0]);
    expect(lineForVisit(quiet, "water")).toBe(LINE_CATALOG.water.lines[0]);
    expect(lineForVisit(quiet, "takeBreak")).toBe(LINE_CATALOG.takeBreak.lines[0]);
    expect(lineForVisit(quiet, "personalReminder")).toBe(
      LINE_CATALOG.personalReminder.lines[0],
    );
  });

  test("long work uses the catalog tag only when the character has no workComplete dialogue", () => {
    expect(lineForVisit(quiet, "workComplete", { longWork: true })).toBe(
      "That was a long stretch. Take the break.",
    );
    expect(lineForVisit(voiced, "workComplete", { longWork: true })).toBe(
      "Ordinary one.",
    );
  });

  test("a list skips the sentence just said when another one is eligible", () => {
    expect(
      chooseLine(["Ordinary one.", "Ordinary two."], "Ordinary one.", () => 0),
    ).toBe("Ordinary two.");
    expect(chooseLine(["Only one."], "Only one.", () => 0)).toBe("Only one.");
  });

  test("an added sentence joins the same catalog", () => {
    const catalog = mergeCatalog([
      { key: "aside", text: "From the person.", longWork: false },
    ]);
    expect(catalog.aside.lines[catalog.aside.lines.length - 1]).toBe(
      "From the person.",
    );
  });
});

describe("personalReminderBubble", () => {
  test("shows the person's text exactly when the visit is on time", () => {
    expect(personalReminderBubble("Call mom", "3:00 PM", false)).toBe("Call mom");
  });

  test("adds the due time when the visit is late", () => {
    expect(personalReminderBubble("Call mom", "3:00 PM", true)).toBe(
      "Call mom (due 3:00 PM)",
    );
  });
});
