# Aside handoff — 2026-09-05 07:44 UTC+05:30

## Context

Continue from the product and architecture guidance in:

- `Docs/README.md`
- `Docs/architecture/PROJECT_CONTEXT.md`
- `Docs/architecture/CODING_AGENT_HANDOFF.md`
- `Docs/architecture/ARCHITECTURE_DECISIONS.md`

The user wants a lightweight, character-agnostic Tauri desktop companion. Do not build integrations, AI, or a generalized scene system before the encounter foundation is reliable.

## Work completed

### Native overlay foundation

- Converted the generated Tauri `main` window into a 480×420 transparent, frameless, fixed-size, always-on-top overlay.
- Kept native window operations in `src-tauri/src/lib.rs`.
- Added direct commands for showing the overlay, hiding it temporarily, and moving it with DPI-aware logical coordinates.
- Enabled Tauri's `macos-private-api` feature and `app.macOSPrivateApi` for future macOS transparency. Direct-download/notarized macOS distribution is acceptable; Mac App Store compatibility is not required.

### Frontend and Three.js slice

- The user initialized Shadcn UI with the Maia preset, Tailwind CSS, and the Button component.
- Added `three@0.185.1` and `@types/three@0.185.4`.
- Added `src/three/EncounterRenderer.ts`, which owns the Three.js scene, camera, lights, GLB loading, animation mixer/action, render loop, and cleanup.
- Added a local animated Fox GLB at `public/models/fox/Fox.glb`; attribution and license details are in `public/models/fox/LICENSE.md`.
- The GLB exposes `Survey`, `Walk`, and `Run`. The milestone selects `Survey`, plays it once, and displays all detected clip names.
- `src/App.tsx` now runs the state cycle `idle → loading → playing → ending → idle`.

## Runtime lifecycle

1. The idle Shadcn card starts an encounter.
2. React invokes Rust's `show_overlay`.
3. `EncounterRenderer.start()` first stops any previous run, initializes or reuses the WebGL renderer, starts the clock/RAF loop, and loads the local Fox GLB.
4. The model is normalized to the overlay, added to the scene, and animated through `AnimationMixer` and `AnimationAction`.
5. After the selected clip duration, or when the user ends the encounter, `EncounterRenderer.stop()` cancels RAF, stops and uncaches the mixer, removes the model, disposes textures/materials/geometries/skeletons, and clears the canvas.
6. Rust hides the native window for 1.4 seconds and restores the idle test card.

The 1.4-second restore is only a development recovery mechanism. There is no tray or external trigger yet, so hiding indefinitely would make another manual run impossible. Production behavior should hide until a native tray/event trigger explicitly shows the overlay.

The `WebGLRenderer` and WebGL context remain allocated but inactive between encounters; the model resources are released and RAF is stopped. React unmount fully disposes the renderer. Benchmark retaining the hidden renderer versus recreating it in a later optimization phase.

## Verified findings

- Windows 11 manual verification passed:
  - transparent desktop around the overlay
  - frameless and always-on-top behavior
  - native movement
  - native hide/show
  - Fox rendered successfully
  - `Survey` played
  - all three clips were listed
  - the encounter completed, hid, restored the idle card, and could run again without restarting
- `bun run build` passes.
- `cargo check --manifest-path src-tauri/Cargo.toml` passes.
- The Vite production build reports a large-chunk warning because Three.js and GLTFLoader produce an approximately 862 KB uncompressed JS chunk. This is not a milestone blocker; consider lazy loading when startup performance is measured.
- The installed Rust stack is locked around Tauri 2.11.5, `tauri-build` 2.6.3, Wry 0.55.1, and Tao 0.35.3.
- Current Tauri web documentation mentions `noRedirectionBitmap`, but this repository's locked `tauri-build` schema rejects that field. It was intentionally removed instead of updating the dependency stack during this milestone.

## Known limitations and deferred work

- macOS has not been built or tested. macOS support and optimization are explicitly deferred.
- `skipTaskbar` is Windows-specific; macOS Dock/accessory behavior remains undecided.
- The idle test card remains visible after the temporary hide. There is no tray/background trigger or hidden-start lifecycle yet.
- Transparent portions of the overlay still capture input; click-through mode is deferred.
- The GLB is loaded again for each encounter. No asset cache or preload policy exists.
- Loading cannot abort the underlying network request, but a generation token detects cancellation and disposes a model that finishes loading after cancellation.
- No animation blending, entrance/exit choreography, dialogue, audio, character manifests, event bus, Pomodoro, Calendar, SLM/MoC, or AI exists.
- The implementation and the user's Shadcn setup are currently uncommitted. Review `git status` before making unrelated changes.

## Suggested next step

The next foundation milestone should be native tray/background lifecycle:

1. Start the overlay hidden.
2. Add a tray command such as “Start test encounter.”
3. Show the overlay from Rust and signal React to begin.
4. Hide indefinitely after cleanup.
5. Repeat without a timed restore.

Keep this as a test trigger; do not add the generalized event or scene systems yet.

## Suggested skills

The next agent should call the relevant Skill tool before work:

- `research` — verify current Tauri 2 tray APIs and Windows/macOS lifecycle behavior from primary sources.
- `diagnosing-bugs` — investigate WebView2 transparency, WebGL cleanup, animation, or repeated-run failures.
- `domain-modeling` — only if changing Aside terminology or recording a new ADR.
