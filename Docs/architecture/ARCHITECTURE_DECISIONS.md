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

## ADR-014 --- Managed Character Package Import

Status: Accepted

Standalone record: [`../adr/0014-managed-character-package-import.md`](../adr/0014-managed-character-package-import.md)

### Decision

Windows folder Import uses one reusable Rust validator, stages a strict data-only Package, then installs an independent copy at `<app-data>/characters/<id>/`. Installed folders are inventory truth; a small state file owns selection and disabled IDs. Tauri's asset protocol exposes only the managed characters directory to the Appearance WebView.

### Reason

Runtime loading from the user's source would retain permissions and make Appearances depend on that folder. Duplicate validator implementations would drift, while IPC transfer or a custom URI protocol would add a second file-serving layer.

### Consequence

Duplicate IDs fail. Reload is the explicit same-ID atomic replacement path; Remove deletes only Aside's copy. Settings lists the complete cast and manages selection, Enable/Disable, Reload, Remove, diagnostics, and Show in Explorer. The same validator can back a later CLI without adding that CLI to this slice. Fox-as-built-in fallback is superseded by ADR-016 once Scout ships.

------------------------------------------------------------------------

## ADR-015 --- Rubber Ducky is the Built-in Character

Status: Superseded by ADR-016

Standalone record: [`../adr/0015-rubber-ducky-built-in-character.md`](../adr/0015-rubber-ducky-built-in-character.md)

### Decision

The shippable Built-in Character was an Aside-owned rubber duck (`rubber-ducky`). Replaced by Scout.

------------------------------------------------------------------------

## ADR-016 --- Scout is the Built-in Character

Status: Accepted

Standalone record: [`../adr/0016-scout-built-in-character.md`](../adr/0016-scout-built-in-character.md)

### Decision

The shippable Built-in Character is an Aside-owned original robot (`scout`). Fox becomes a debug fixture like Spider-Man.

### Reason

Fox is a Khronos fixture. A duck was the wrong overlay read. Scout is a simple cream biped with a visor and one red stripe: original, overlay-readable, and modelable in Blender without copying WALL-E or a tutorial mesh.

### Consequence

Author in Blender from `Docs/research/scout-reference.jpg`. Real idle / walk / talk Clips. Scout is the Built-in fallback; Fox is debug-only. Do not ship Mixamo clips.

------------------------------------------------------------------------

## ADR-017 --- Aside selects a published Scene variant

Status: Accepted

Standalone record: [`../adr/0017-capability-selects-scene-variant.md`](../adr/0017-capability-selects-scene-variant.md)

### Decision

A Capability is an Aside-owned requirement. The Package lists the Scene variants that can meet it, and Aside selects one. The first Capability is `visit`, with variants `walk-on` and `in-place`. Aside prefers `walk-on` when it is listed and valid. Manifest Format `1` replaces Format `0`.

### Reason

One Scene for every Character cannot tell a swing, a walk, and a still visit apart without either Package-owned Scenes or a Clip per fantasy. Publishing the beats, and letting the Clip wear the costume, keeps Triggers, the Stage, and Send away in Aside.

### Consequence

Format `1` requires a `visit` list. `idle` and `talk` stay required mappings. `walk` is required only for `walk-on`, and it means the in-place Clip played while Aside moves the Character. Import checks those Clips. A missing talk Clip still plays idle. Playback does not switch variants. Agents author Packages against published variants only.

------------------------------------------------------------------------

## ADR-018 --- Settings can author a Package; the Line catalog speaks when Dialogue is empty

Status: Accepted. Built.

Standalone record: [`../adr/0018-settings-authored-package-and-line-catalog.md`](../adr/0018-settings-authored-package-and-line-catalog.md)

### Decision

Settings can create a Package from a GLB. The person assigns idle, talk, and the entrance Clip, and chooses `walk-on` or `in-place`. The entrance Clip may be a walk, a fly, or a swing. Aside writes the Package with empty Dialogue and Import installs it. The Line catalog speaks until that Character has Dialogue for the Trigger. Dialogue lists are Format `2`. Format `1` stays valid.

### Reason

A finished folder is the wrong first step for someone who has a model and does not know Clip names. A shipped, tagged list of sentences varies the visit without a model call, a search index, or a new Trigger.

### Consequence

The Package ID comes from the whole display name. Reserved ids stay `scout`, `fox`, and `spider-man`. An edit that keeps the Package ID asks with an Alert Dialog before replacing Aside's copy. Before Save, the form can play those choices as **Make an appearance**. That visit does not write a Package, does not change the Selected Character, and has no Dialogue, so the Line catalog speaks. The Appearance surface opens after the Settings request returns, because opening it during the request freezes Settings on Windows. Long Work is a finished Work interval of at least 50 minutes and narrows `workComplete` only. Folder Import stays. Chains of Scenes, other travel paths, desk-time tracking, on-device generation, and the AI harness stay later.

------------------------------------------------------------------------

## ADR-020 --- A visit waits for whole Plays

Status: Accepted. Built.

Standalone record: [`../adr/0020-visit-waits-for-whole-plays.md`](../adr/0020-visit-waits-for-whole-plays.md)

### Decision

A visit step waits for a whole number of Plays of its Clip. The fixed 1.2s, 2.2s, and 1.0s clocks are removed. Talk and entrance default to 1 Play. The idle count is optional: unset, the idle Clip is only the landing frame; set, the Character holds that many Plays at the rest spot before the line. The counts belong to the Character in Manifest Format `3`. Format `1` and Format `2` stay valid and mean those defaults.

### Reason

The clocks were stopping Clips mid-way, and holding a short talk Clip's last frame until 2.2s. A typed duration or a sped-up Clip would keep that mismatch. An idle hold on every Character would add a rest the installed Packages were not authored with.

### Consequence

Built. The scene waits for whole Plays. Play counts and Dialogue lists are now part of [CHARACTER_PACKAGE_FORMAT.md](../CHARACTER_PACKAGE_FORMAT.md) (originally introduced as Format `3` before pre-beta consolidation). Test Appearance plays the form's counts and does not write the Package. The Built-in Character has no Edit control, so Scout stays at 1 Play and no idle hold. One line covers the whole talk step. Send away still stops the Clip that is playing. The published variants stay `walk-on` and `in-place`.

------------------------------------------------------------------------

### O-001 --- Keep WebView alive vs recreate

Accepted in [ADR 0019](../adr/0019-release-appearance-surface-at-idle.md). Built. The Appearance surface is prepared during the last 2 seconds of a running Pomodoro, and during the last 2 seconds before a random deadline that is still ahead and would be allowed. It is shown when that Trigger is due, and released at Idle. **Make an appearance** starts at its Trigger. A random deadline that is already 2 or more seconds old is rolled forward and is not a Missed Appearance. A visit that is not on the Stage within 2 seconds is a Missed Appearance.

Compare:

A. hidden reusable renderer/WebView B. destroy/recreate after Appearances

Windows 2026-09-05 Task Manager sample (CPU-process working set only): idle after an Appearance kept WebView2 around 2.2 MB with 0% CPU; an Appearance peaked around 25–31 MB and did not grow on the second run. Do not treat Task Manager 0% during an Appearance as a true active-CPU figure.

Windows 2026-10-21, debug `tauri dev` on this machine, cold start, then two visits from the debug control CLI. Figures are the working set of `aside.exe` plus the six WebView2 processes for this app (browser, renderer, GPU, network, storage, crashpad). Other `msedgewebview2` processes were excluded. CPU is total process CPU time over the following second.

- Hidden before the first visit: aside 31.2 MB, WebView 327.9 MB working set (156.9 MB private), 0.031s CPU
- During the first visit: aside 31.4 MB, WebView 363.8 MB (203.5 MB private), 0.203s CPU
- Hidden after the first visit: aside 31.4 MB, WebView 370.6 MB (203.2 MB private), 0s CPU
- During the second visit: aside 31.4 MB, WebView 376.8 MB (208.8 MB private), 0.156s CPU
- Hidden after the second visit: aside 31.4 MB, WebView 375.3 MB (205.5 MB private), 0s CPU

The second visit stayed on the first visit's plateau, and the hidden process used about no CPU. The hidden WebView did not drop back to the September figure. This page is the dev build (Vite plus a loaded Character), so it is not an unsigned-build measurement. A stays unconfirmed.

Windows 2026-11-15, unsigned installer on a clean Windows 11 VM, idle before any visit, same process set. aside 26 MB working set (4.6 MB private). WebView 335.1 MB working set (121.4 MB private). CPU 0.016s over the next second. One `aside.exe`, on the console session. The hidden surface is large on the release build too. No visit was driven, so hidden-after-visit and show-to-first-frame are still unrecorded. Full write-up: [2026-11-15 Windows VM idle memory](../research/2026-11-15_windows-vm-idle-memory.md).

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
