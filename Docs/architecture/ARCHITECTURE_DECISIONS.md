# Architecture Decision Log

## ADR-001 --- Tauri instead of Electron

Status: Accepted

### Decision

Use Tauri 2 + Rust as the desktop shell.

### Reason

The product is a lightweight background utility with occasional
rendering. Electron's bundled Chromium runtime is unnecessary overhead
for this use case.

### Consequence

Native behavior belongs in Rust/Tauri; the frontend remains a
TypeScript/WebView layer.

------------------------------------------------------------------------

## ADR-002 --- Three.js instead of raw wgpu

Status: Accepted

### Decision

Use Three.js for the 3D character renderer.

### Reason

The product needs GLB/GLTF loading, skeletal animation, cameras,
materials, lighting, and rapid iteration. Three.js provides these
capabilities without requiring the team to implement a
rendering/asset/animation stack.

### Consequence

Do not build a custom GLTF/skinning system unless a future, measured
requirement makes it necessary.

------------------------------------------------------------------------

## ADR-003 --- Bun as development tooling

Status: Accepted

### Decision

Use Bun for package management, TypeScript tooling, scripts, and
development workflow.

### Reason

The team wants fast iteration and a simple JS/TS toolchain.

### Consequence

Bun is not a mandatory production background runtime. The packaged
desktop application should primarily be the Tauri/Rust application plus
frontend assets.

------------------------------------------------------------------------

## ADR-004 --- Event-driven encounter engine

Status: Accepted

### Decision

Integrations produce events; events select scenes; scenes control
characters.

### Reason

Pomodoro, Calendar, Random, and future integrations should not know
anything about Three.js implementation details.

### Consequence

Use:

Event -\> Scene selection -\> Scene runner -\> Character controller -\>
Renderer

------------------------------------------------------------------------

## ADR-005 --- On-demand rendering

Status: Accepted

### Decision

Do not continuously render a 3D scene when no encounter is active.

### Reason

The application is primarily a background utility. Rendering should
happen only while a character encounter is visible.

### Consequence

The renderer needs explicit start/stop lifecycle management.

------------------------------------------------------------------------

## ADR-006 --- Small overlay window

Status: Accepted

### Decision

Prefer a small transparent native overlay around the character instead
of a fullscreen transparent window.

### Reason

Smaller windows reduce unnecessary surface area and make the native
overlay model more appropriate for the product.

### Consequence

Placement and animation may involve moving/resizing the native overlay.

------------------------------------------------------------------------

## ADR-007 --- Character-agnostic assets

Status: Accepted

### Decision

Treat characters as data/assets described by manifests.

### Reason

The platform should support many characters and scenes.

### Consequence

Spider-Man is a development/example character, not the engine
architecture. Extended by ADR-011: the runtime loads on-disk Packages.

------------------------------------------------------------------------

## ADR-008 --- Rust-owned Appearance lifecycle

Status: Accepted

Standalone record: [`../adr/0008-rust-owned-appearance-lifecycle.md`](../adr/0008-rust-owned-appearance-lifecycle.md)

### Decision

Rust is the authority for each Appearance (`Idle | Presenting | Cancelling`) and the native overlay. React/Three.js own presentation, validate event payloads with Zod, and report terminal outcomes through typed commands keyed by Appearance ID.

### Reason

Tray dismissal and hidden-window recovery must keep working when frontend loading or rendering fails or completes late.

### Consequence

Start is ignored outside `Idle`. “Send away” immediately cancels. Phase 1 Appearances are ambient and click-through. Zustand holds serializable UI state only; Three.js objects stay outside the store.

------------------------------------------------------------------------

## ADR-009 --- Deadline-based Pomodoro with two JSON files

Status: Accepted

Standalone record: [`../adr/0009-deadline-pomodoro-file-persistence.md`](../adr/0009-deadline-pomodoro-file-persistence.md)

### Decision

Rust owns a two-phase Work/Break Pomodoro using a monotonic clock while running and a persisted UTC deadline for restart/sleep recovery. Persist versioned `settings.json` and `timer-state.json` with atomic replace. Emit generic completion Triggers; do not let timer code call Three.js.

### Reason

A frontend tick would keep the WebView busy at idle. One JSON document would couple durable user defaults to volatile timer writes. SQLite is not justified for a single-process snapshot.

### Consequence

Completion transitions to Ready for the next phase and waits for explicit Start. Sleep and Quit count as elapsed time, with a 5-minute catch-up grace. Pause freezes the timer; Snooze suppresses Appearances. Duration edits apply to future intervals only.

------------------------------------------------------------------------

## ADR-010 --- Bounded random skip-and-reschedule

Status: Accepted

Standalone record: [`../adr/0010-bounded-random-skip-reschedule.md`](../adr/0010-bounded-random-skip-reschedule.md)

### Decision

Random scheduling is on by default with conservative local bounds. Due visits that cannot present are skipped and rescheduled, never queued. Persist random runtime state separately from the Pomodoro snapshot.

### Reason

Queuing a missed random visit would stack interruptions after Work. Mixing random deadlines into `timer-state.json` would rewrite volatile scheduler state on every timer transition.

### Consequence

Pause still does not suppress random visits. Snooze and Running Work do. Daily cap counts presented random Appearances only. Send away cooldown applies only to random Appearances.

------------------------------------------------------------------------

## ADR-011 --- On-disk Character Package

Status: Accepted

Standalone record: [`../adr/0011-on-disk-character-package.md`](../adr/0011-on-disk-character-package.md)

### Decision

A Package is a versioned on-disk folder for exactly one Character. Fox is a loaded in-repo Package; Spider-Man is development-only. Scenes stay in Aside. No plugin runtime and no Capability language in Phase 2.

### Reason

ADR-007 already treats Characters as Manifest data. An in-code Fox fixture would contradict Package-as-folder and make Phase 3 import the first disk load.

### Consequence

Manifest format `0` with required `idle` / `walk` / `talk`. Optional dialogue uses Scene-owned names. Debug tray picks among loaded Packages; release always uses Fox. Presentation is Package-owned (ADR-013). Do not let Tailwind/Vite scan `Docs/asserts` GLBs.

------------------------------------------------------------------------

## ADR-012 --- Clip Fallback to idle

Status: Accepted

Standalone record: [`../adr/0012-clip-fallback-to-idle.md`](../adr/0012-clip-fallback-to-idle.md)

### Decision

Required Action keys stay `idle`, `walk`, and `talk`. A missing mapped Clip plays the idle Clip. A missing idle Clip fails the Appearance.

### Reason

Fail-on-any-missing-Clip blocked a second Package. Skipping beats or omitting Actions would change Scenes or hide incomplete Manifests. Capability-selected Scene variants are Phase 3.

### Consequence

Scene selection stays Trigger + Stage. Existing tests that expect a throw on a missing `walk` Clip must expect idle Fallback instead.

------------------------------------------------------------------------

## ADR-013 --- Package-owned Presentation

Status: Accepted

Standalone record: [`../adr/0013-package-owned-presentation.md`](../adr/0013-package-owned-presentation.md)

### Decision

The overlay stays Y-up / feet down. A Package that does not match declares Presentation (Spider-Man `rotateZDeg: 180`). The engine applies the Manifest; it does not guess up-axis.

### Reason

Fox already stands correctly in the same overlay. An engine-wide flip would invert Fox. The MFF Sketchfab FBX is Z-up with extra web/skill meshes.

### Consequence

Fox omits Presentation. Hide leftover Package props; do not retarget the camera. Swing Scenes remain out of scope. Spider-Man still stands wrong after `rotateZDeg: 180` (2026-09-07); accepted leftover, not an engine bug.

------------------------------------------------------------------------

### O-001 --- Keep WebView alive vs recreate

Needs more measurement (macOS, first-frame latency, GPU process).

Compare:

A. hidden reusable renderer/WebView B. destroy/recreate after Appearances

Windows 2026-09-05 Task Manager sample (CPU-process working set only): idle after an Appearance kept WebView2 around 2.2 MB with 0% CPU; an Appearance peaked around 25–31 MB and did not grow on the second run. That supports A for now. Do not treat Task Manager 0% during an Appearance as a true active-CPU figure.

### O-002 --- Renderer window size strategy

Needs prototype.

Options:

A. fixed character-sized overlay B. dynamically resized to model bounds
C. larger scene window for cinematic movement

Start with A.

### O-003 --- Dialogue presentation

Accepted for Phase 1: short static HTML overlay text in the Appearance
WebView. No audio, TTS, or Three.js speech bubbles.

Revisit if a later Scene needs a different presentation.

### O-004 --- Audio

Not required for first milestone.

Future requirements may include: - character voice - sound effects -
spatial-ish presentation - mute/volume settings

### O-005 --- Asset compression

Investigate later: - Draco - Meshopt - KTX2/Basis textures

Only after the first uncompressed GLB pipeline works.
