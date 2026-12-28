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
        <div className="pointer-events-none absolute inset-x-5 top-6 flex justify-center">
          <p
            key={dialogue}
            className="aside-glass aside-bubble-enter max-w-[26rem] break-words rounded-2xl border px-4 py-2.5 text-center text-[0.8125rem] leading-5 font-medium text-foreground shadow-2xl"
          >
            <span
              aria-hidden="true"
              className="mr-2 inline-block size-1.5 -translate-y-px rounded-full bg-brand align-middle"
            />
            {dialogue}
          </p>
        </div>
      ) : null}

      <span className="sr-only" aria-live="polite">
        {status}
      </span>
    </main>
  );
}

export default App;
