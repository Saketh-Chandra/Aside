import { describe, expect, test } from "bun:test";
import { LoadGeneration, takeIfCurrent } from "./loadGuard";

describe("stale async load disposal", () => {
  test("disposes a model that finishes after cancellation", () => {
    const guard = new LoadGeneration();
    const generation = guard.next();
    const disposed: string[] = [];

    guard.cancel();

    expect(() =>
      takeIfCurrent({ id: "fox" }, generation, guard, (value) => {
        disposed.push(value.id);
      }),
    ).toThrow(/cancelled while loading/);

    expect(disposed).toEqual(["fox"]);
  });

  test("keeps a model that finishes on the current generation", () => {
    const guard = new LoadGeneration();
    const generation = guard.next();
    const disposed: string[] = [];
    const model = takeIfCurrent({ id: "fox" }, generation, guard, (value) => {
      disposed.push(value.id);
    });

    expect(model.id).toBe("fox");
    expect(disposed).toEqual([]);
  });
});
