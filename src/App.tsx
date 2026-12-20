import { useRef } from "react";
import "./App.css";
import { useAppearanceRuntime } from "./appearance/useAppearanceRuntime";
import { useAppearanceStore } from "./appearance/store";

function App() {
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const dialogue = useAppearanceStore((state) => state.dialogue);
  const status = useAppearanceStore((state) => state.status);
  const phase = useAppearanceStore((state) => state.phase);

  useAppearanceRuntime(canvasRef);

  return (
    <main className="relative size-full overflow-hidden bg-transparent">
      <canvas
        ref={canvasRef}
        className="pointer-events-none absolute inset-0 size-full"
        aria-hidden="true"
      />

      {dialogue && phase === "playing" ? (
        <p className="pointer-events-none absolute inset-x-8 top-6 break-words rounded-2xl border border-white/15 bg-neutral-950/80 px-4 py-3 text-center text-sm text-white shadow-2xl backdrop-blur">
          {dialogue}
        </p>
      ) : null}

      <span className="sr-only" aria-live="polite">
        {status}
      </span>
    </main>
  );
}

export default App;
