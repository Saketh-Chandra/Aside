import { describe, expect, test } from "bun:test";
import { sceneDirectionFromStage } from "./stage";

describe("sceneDirectionFromStage", () => {
  test("uses the nearer horizontal side", () => {
    expect(sceneDirectionFromStage("right")).toBe("right");
    expect(sceneDirectionFromStage("bottomRight")).toBe("right");
    expect(sceneDirectionFromStage("left")).toBe("left");
    expect(sceneDirectionFromStage("bottomLeft")).toBe("left");
  });
});
