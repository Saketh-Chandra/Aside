---
name: aside-three-phase-roadmap
overview: Turn the working Windows overlay/Three.js prototype into a reliable Appearance runtime, add Pomodoro and bounded random daily-use loops, then deliver a customizable cross-platform private alpha. The active implementation scope ends at Phase 3; Phases 4–5 record post-alpha stabilization and creator-ecosystem direction without pulling that architecture forward.
todos:
  - id: phase-1-appearance
    content: Implement and verify the tray-driven, cancellable Windows Appearance lifecycle with normalized character actions and no idle rendering.
    status: pending
  - id: phase-2-daily-utility
    content: Add the separate settings window, resilient local Pomodoro, bounded random scheduler, and versioned file persistence.
    status: pending
  - id: phase-3-custom-alpha
    content: Add safe local character-package import, validate declarative capabilities across packages, reach macOS parity, and produce private-alpha artifacts.
    status: pending
  - id: roadmap-domain-docs
    content: Maintain the roadmap, canonical Appearance glossary, package authoring documentation, architecture decisions, and third-party asset attribution as each gate is completed.
    status: pending
isProject: false
---

# Aside Roadmap — Active Three Phases and Future Horizons

## Product and domain contract

- Capture this roadmap in [`Docs/ROADMAP.md`](Docs/ROADMAP.md) and make **Appearance** the canonical lifecycle term in [`Docs/ASIDE_NAMING_SYSTEM.md`](Docs/ASIDE_NAMING_SYSTEM.md): `Trigger → engine policy → character capability/behavior → Scene → Appearance`.
- Keep character packages declarative and data-only. Aside owns timing and trigger policy; packages own identity, assets, animation mappings, static dialogue, and—only after the package contract is proven—bounded optional behaviors.
- Add [`THIRD_PARTY_ASSETS.md`](THIRD_PARTY_ASSETS.md). Record source, creator, exact license, attribution, and verification date; keep Spider-Man development-only and outside the runtime’s required assets.
- Start with versioned JSON/file persistence and local logs. Add a persistence boundary, not a database abstraction; reassess SQLite only when atomic updates, migrations, querying, or concurrent structured state make files demonstrably unreliable.

```mermaid
flowchart LR
    Trigger[Trigger] --> Policy[EnginePolicy]
    Policy --> Capability[CharacterCapability]
    Capability --> Scene[Scene]
    Scene --> Appearance[AppearanceLifecycle]
    Appearance --> Overlay[NativeOverlay]
    Appearance --> Character[CharacterRuntime]
```

## Phase 1 — Prove the Appearance lifecycle

**Outcome:** Aside launches hidden on Windows and can repeatedly run, dismiss, cancel, and recover from one complete `enter → short dialogue → exit → cleanup` Appearance without leaving a render loop or visible overlay behind.

- Replace the development card/timed restore in [`src/App.tsx`](src/App.tsx) and [`src-tauri/src/lib.rs`](src-tauri/src/lib.rs) with a tray-owned lifecycle: hidden startup, “Start test appearance,” “Send away,” and Quit; Rust shows/positions/hides the overlay and signals React through explicit Tauri events.
- Refactor [`src/three/EncounterRenderer.ts`](src/three/EncounterRenderer.ts) into narrowly scoped Appearance components only as needed now: renderer lifecycle, character loading/control, a cancellable ordered Scene runner, and an Appearance coordinator. Remove Fox-specific URLs/clip names from runtime code and map normalized actions through a minimal internal character manifest.
- Implement one Windows Scene using the existing legal Fox fixture: entrance choreography, optional short HTML speech bubble, mapped animation/idle, exit, cancellation, and recoverable errors. No generalized behavior language yet.
- Add ambient input behavior: click-through while the character performs, with reliable tray dismissal; isolate platform-specific click-through and logical monitor placement in Rust.
- Verify single- and mixed-DPI multi-monitor placement, missing model/animation failure, cancellation during load/playback, quit during an Appearance, and repeated runs. Record idle/active CPU and RAM, show-to-first-frame time, and whether retaining the inactive renderer remains acceptable.
- Add focused tests for manifest validation, Scene sequencing/cancellation, stale async-load disposal, and lifecycle state transitions; add typecheck/test scripts alongside existing build checks.

**Exit gate:** Windows starts hidden, a tray trigger completes the full Appearance and returns to hidden idle, “Send away” works at every stage, failures recover without killing the tray app, RAF is stopped at idle, and a repeated-run soak plus TypeScript/Rust checks pass.

## Phase 2 — Prove daily utility

**Outcome:** Aside can be used every day as a minimal Pomodoro companion and a conservative ambient companion without becoming disruptive.

- Add a separate React/Shadcn settings window; keep the transparent Appearance window presentation-only. The tray exposes timer status, start/pause/reset, pause/snooze Appearances, settings, and quit.
- Implement an Aside-owned Pomodoro scheduler in Rust using persisted deadlines rather than a continuously ticking frontend. Define sleep/restart/clock-change recovery and emit generic triggers such as `pomodoro.work_completed`; do not let timer code invoke Three.js directly.
- Implement bounded random scheduling with active hours, randomized interval range, daily cap, cooldown after dismissal, and pause/snooze. Keep it local and do not inspect application content or add activity/fullscreen sensing.
- Persist validated settings and minimal scheduling state in app-data JSON with atomic replacement and schema versioning. Keep Appearance history to bounded diagnostic records only if it is needed to explain scheduling behavior.
- Formalize character package v0 as assets + manifest + normalized animation mappings + optional static dialogue. Keep Scenes in Aside while exercising the format with the built-in Fox fixture and the development-only Spider-Man package; define deterministic capability fallback when an action is unavailable.
- Add trigger routing and Scene selection tests, timer recovery tests, random-boundary/cooldown tests, settings migration tests, and an end-to-end development harness that can advance time deterministically.

**Exit gate:** Pomodoro and random policies independently produce compatible Appearances, survive restart/sleep according to documented rules, respect active hours/caps/cooldowns/pause, remain dismissible, and do not run a frontend timer or renderer while idle.

## Phase 3 — Prove customization and private-alpha readiness

**Outcome:** Invited users can run an unsigned Windows or macOS build, get a complete IP-safe built-in character out of the box, and import a local character package without developer help.

- Follow the implementation order **validated Import → original Character → Capability language**. Do not let creator tooling or Capability design expand the first Windows folder-import slice.
- Add validated local **folder import first** through settings: copy into app data, require a versioned text manifest, constrain supported file types/sizes/paths, detect duplicate IDs, report actionable errors, and allow disable/remove/reload. Do not execute package code or add a plugin runtime.
- Ship one complete original or appropriately licensed built-in character after Import is proven. Retain a second minimal fixture to verify package portability; do not distribute Spider-Man unless character/trademark rights are separately verified.
- Only after Import and the original Character expose real variation, evolve the package schema to declarative capability behaviors. The engine selects a required capability and the package supplies a bounded compatible Scene/variant; packages still cannot define triggers or schedules.
- Ship version-matched local documentation for the minimum package schema, capability vocabulary, fallback behavior, sample package, compatibility policy, diagnostics, and attribution requirements needed for technical alpha imports. Defer the CLI executable, polished creator workflows, and official agent skills to Phase 5; they must reuse the tool-neutral contract and validator rather than redefine them.
- Reach macOS parity for tray/background behavior, transparency, focus, click-through, Dock/taskbar treatment, monitor scaling, resource cleanup, and package storage/import. Keep OS-specific implementation behind native boundaries and preserve Windows behavior.
- Profile both platforms, then decide and record whether the hidden WebView/renderer is retained or recreated and whether a bounded decoded-asset cache is warranted. Introduce SQLite with a lightweight local-first ORM only if the recorded file-persistence pain meets the earlier threshold; no Turso/cloud sync.
- Produce versioned unsigned Windows/macOS artifacts with first-run/OS-warning instructions, privacy notes, license notices, a local diagnostic-log export, and a manual alpha test checklist. Automatic updates and store distribution remain deferred.

**Exit gate:** Clean-machine Windows and macOS alpha installs/launches are documented and tested; the built-in character works immediately; a malformed package fails safely; a valid local package imports and participates in Pomodoro/random Appearances; lifecycle, dismissal, idle-resource, and regression suites pass on both platforms.

## Post-alpha horizons — not current implementation scope

Phases 4–5 begin only after the Phase 3 exit gate. They express sequencing and product philosophy, not permission to prebuild abstractions during Phases 1–3.

## Phase 4 — Stabilize and enhance

**Outcome:** Aside becomes reliable, polished, and enjoyable before the creation system is exposed broadly.

- Prioritize defects and friction observed through real alpha use: crash/error recovery, lifecycle/resource leaks, scheduling and dismissal behavior, package compatibility, settings UX, accessibility, and cross-platform inconsistencies.
- Improve Appearance timing, animation transitions, visual quality, and measured performance without replacing the proven runtime model.
- Make only small enhancements justified by alpha feedback. Do not add major architectural systems, speculative integrations, or creator-platform infrastructure.
- Maintain regression coverage for every resolved lifecycle, scheduler, package, and platform issue.

**Exit gate:** The core runtime, scheduling, settings, and package contract are stable enough to expose creation conventions without changing underneath creators at the same time.

## Phase 5 — Enable user-created characters

**Outcome:** Users can create and customize data-only character packages with ordinary text/Git tools and the coding or AI harness they already use.

- Publish a stable, versioned character-package specification covering manifests, assets, normalized animation capabilities, static dialogue, bounded declarative behaviors, validation, attribution, compatibility, and local testing.
- Provide small canonical examples, schemas, a validator with actionable diagnostics, and install/reload workflows for folders and shared archives. Distribution may use local files and Git repositories; no centralized marketplace is required.
- Provide official, versioned agent skills/instructions for Cursor, Codex, Claude Code, and comparable harnesses. Keep the guidance tool-neutral at its core and test it against representative “create an Aside character” tasks.
- Preserve the engine boundary: packages customize the cast and compatible behavior, but cannot execute arbitrary code, define triggers, or control scheduling policy.
- Keep Aside useful out of the box with at least one high-quality built-in character. Treat community creation as an extension of the reliable engine, not a substitute for it.

**Exit gate:** A user or coding agent can start from the published conventions, create a valid package, pass validation, install/reload it, and run compatible Appearances without modifying Aside or executing package code.

> **Aside provides the stage. Users create the cast.**