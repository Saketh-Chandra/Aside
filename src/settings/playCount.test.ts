import { describe, expect, test } from "bun:test";
import { parsePlayCount } from "./playCount";

describe("parsePlayCount", () => {
  test("accepts a whole number of at least 1", () => {
    expect(parsePlayCount("1")).toBe(1);
    expect(parsePlayCount(" 12 ")).toBe(12);
  });

  test("rejects zero, fractions, and an empty field", () => {
    expect(parsePlayCount("0")).toBeNull();
    expect(parsePlayCount("1.5")).toBeNull();
    expect(parsePlayCount("")).toBeNull();
    expect(parsePlayCount("-2")).toBeNull();
  });
});
