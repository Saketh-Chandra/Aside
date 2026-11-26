import type { CharacterRecord } from "./characters";

export type VisitChoice = "walk-on" | "in-place";

export type EditDraft = {
  displayName: string;
  sourceGlb: string | null;
  visit: VisitChoice;
  idle: string;
  talk: string;
  entrance: string;
  talkPlays: number;
  entrancePlays: number;
  idlePlays?: number;
};

export function editDraft(character: CharacterRecord): EditDraft {
  const visit = character.visit ?? [];
  const choice: VisitChoice =
    visit.includes("in-place") && !visit.includes("walk-on") ? "in-place" : "walk-on";
  return {
    displayName: character.displayName,
    sourceGlb: character.modelPath ?? null,
    visit: choice,
    idle: character.animations?.idle ?? "",
    talk: character.animations?.talk ?? "",
    entrance: character.animations?.walk ?? "",
    talkPlays: character.plays?.talk ?? 1,
    entrancePlays: character.plays?.walk ?? 1,
    idlePlays: character.plays?.idle,
  };
}

export function clipsIncluding(value: string, clips: string[]): string[] {
  if (value !== "" && !clips.includes(value)) {
    return [value, ...clips];
  }
  return clips;
}
