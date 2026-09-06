import type { Stage } from "../appearance/events";
import type { SceneDirection } from "./types";

export function sceneDirectionFromStage(stage: Stage): SceneDirection {
  switch (stage) {
    case "left":
    case "bottomLeft":
      return "left";
    case "right":
    case "bottomRight":
      return "right";
  }
}
