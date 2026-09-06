# Aside handoff — Appearance edge stage

## Next-session objective

Place the Appearance overlay on a **desktop edge**, not the screen center. Fox first. Random visits may pick among a small set of stages. Do not build Spider-Man swing choreography or a fullscreen flight.

## Why this session exists

The 3D enter is only a left/right offset inside a **centered** 480×420 overlay (`src-tauri/tauri.conf.json` `"center": true`). The character therefore lands in the middle of the desktop. Product intent: an aside from the wings.

Agreed split (do not relitigate unless something in code contradicts it):

- **Engine / Rust:** pick a **stage** and move the small native overlay to the monitor work area before `appearance://start`.
- **Scene / Three.js:** enter and exit toward that same side inside the overlay.
- **Random:** vary stage. Pomodoro / tray test can stay `right` until there is a reason to vary them.
- **v0 stages:** `right`, `left`, `bottomRight`, `bottomLeft`. Skip top / from-above for now (taskbar, camera, small-overlay model).
- **Spider-Man swing:** character Scene + clip later, still inside the small overlay at a corner — not a monitor-wide animation. Spider-Man stays development-only.

ADR-006 already allows moving/resizing the overlay. O-002 is still “fixed character-sized overlay.” Mixed-DPI multi-monitor placement remains a Phase 1 leftover; this slice should use the work area of the relevant monitor, not rewrite the renderer.

## Phase 2 status (already shipped this conversation)

Do not restart Pomodoro or random policy.

- Pomodoro first slice: Rust deadlines, settings window, `settings.json` / `timer-state.json`, recovery, Triggers `pomodoro.work_completed` / `pomodoro.break_completed`.
- Decisions: `Docs/adr/0009-deadline-pomodoro-file-persistence.md`, glossary `CONTEXT.md`.
- Bounded random: skip-and-reschedule, conservative defaults, `random-state.json`. Decisions: `Docs/adr/0010-bounded-random-skip-reschedule.md`.
- Settings: destroy on close (no background “WebView2: Aside settings”); Save stays in a footer; native `confirm` on close was removed because it deadlocked Tauri close.
- Debug-only tray item **Make a random appearance** (`cfg!(debug_assertions)` in `src-tauri/src/tray.rs`) fires `random.appearance` without counting toward the daily cap.

Roadmap and Phase 2 exit gate: `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md`. Package v0 / second character still deferred.

## Required reading

- `Docs/adr/0006` via `Docs/architecture/ARCHITECTURE_DECISIONS.md` (small overlay; placement may move the window)
- `Docs/adr/0008-rust-owned-appearance-lifecycle.md`
- `Docs/architecture/tauri-2-tray-events-lifecycle.md` (Tauri 2.11 tray/windows; extend for monitor work area / DPI if needed)
- `src-tauri/src/lib.rs` (`present_overlay`, start payload)
- `src/appearance/events.ts` (Zod start payload)
- `src/character/CharacterController.ts` (enter/exit X offset only)
- `src/scene/selectScene.ts` / `src/scene/types.ts` (`SceneDirection` is currently `"left" | "right"`)

## Implementation sketch (demand-driven)

1. Rust computes stage + overlay `x,y` from the work area; `set_position` (and keep the window small) before emit.
2. Add `stage` (or equivalent) to `AppearanceStart`; Zod on the frontend.
3. Scene enter/exit direction derived from stage (corners use the nearer horizontal side unless a later Scene needs vertical offset).
4. Random scheduler or appearance start picks a stage; tray test / Pomodoro default `right`.
5. Do not add swing animations, fullscreen overlay, or package capability language in this slice.

Create a standalone ADR only if monitor-selection or logical-vs-physical pixels is a real, surprising trade-off.

## Suggested skills

- `research` — Tauri 2.11 monitor work area, `PhysicalPosition` vs logical pixels, current-monitor vs primary, against this repo’s locked stack
- `domain-modeling` — if “stage” is locked as the glossary term, add it to `CONTEXT.md` / `Docs/ASIDE_NAMING_SYSTEM.md` when it crystallises
- `diagnosing-bugs` — if edge placement breaks click-through, mixed-DPI, or idle hide
