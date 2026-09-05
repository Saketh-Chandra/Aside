import { create } from "zustand";

export type PresentationPhase = "idle" | "loading" | "playing" | "cleaning";

type AppearanceUiState = {
  appearanceId: string | null;
  phase: PresentationPhase;
  dialogue: string | null;
  status: string;
  begin: (appearanceId: string) => void;
  setPhase: (phase: PresentationPhase) => void;
  setDialogue: (dialogue: string | null) => void;
  setStatus: (status: string) => void;
  reset: () => void;
};

const idleStatus = "Aside is ready.";

export const useAppearanceStore = create<AppearanceUiState>((set) => ({
  appearanceId: null,
  phase: "idle",
  dialogue: null,
  status: idleStatus,
  begin: (appearanceId) =>
    set({
      appearanceId,
      phase: "loading",
      dialogue: null,
      status: "A character is making an appearance.",
    }),
  setPhase: (phase) => set({ phase }),
  setDialogue: (dialogue) => set({ dialogue }),
  setStatus: (status) => set({ status }),
  reset: () =>
    set({
      appearanceId: null,
      phase: "idle",
      dialogue: null,
      status: idleStatus,
    }),
}));
