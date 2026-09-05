import { parseCharacterManifest } from "./manifest";

export const foxManifest = parseCharacterManifest({
  id: "fox",
  displayName: "Fox",
  modelUrl: "/models/fox/Fox.glb",
  animations: {
    idle: "Survey",
    walk: "Walk",
    talk: "Survey",
  },
  dialogue: {
    testAppearance: "Just checking in.",
  },
});
