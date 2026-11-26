import { describe, expect, test } from "bun:test";
import { clipPlayProgress } from "./playProgress";

describe("clipPlayProgress", () => {
  test("starts at the first frame", () => {
    expect(clipPlayProgress(0, 0, 1.333, 2)).toBe(0);
  });

  test("a wrapped pass is one Play of the total", () => {
    expect(clipPlayProgress(1, 0, 1, 2)).toBe(0.5);
  });

  test("the last frame of the last Play is the end", () => {
    expect(clipPlayProgress(0, 1.458, 1.458, 1)).toBe(1);
    expect(clipPlayProgress(1, 1, 1, 2)).toBe(1);
  });

  test("a zero-length Clip is already finished", () => {
    expect(clipPlayProgress(0, 0, 0, 3)).toBe(1);
  });
});
