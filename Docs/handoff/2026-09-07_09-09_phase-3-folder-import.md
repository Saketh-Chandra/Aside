# Aside handoff — Windows folder Import is in

## Next-session objective

Phase 3 first slice (validated local folder Import on Windows) is in. Do not restart it. Next coded work is the **original Character** after this Import path has been used for real, not Capability language, not macOS, not unsigned artifacts.

## Shipped (do not restart)

Settings can Import a local Character folder. The Rust validator is authoritative: format `0`, flat allowlist, size limits, reserved/duplicate IDs, GLB container + idle Clip, structured diagnostics. Import stages, re-validates, then copies to `<app-data>/characters/<id>/`. The source path is not retained.

Installed folders are inventory. `character-state.json` stores only the Selected Character and disabled imported IDs. Successful Import enables and selects that Character without starting an Appearance. Fox remains the built-in always-enabled fallback.

Imported rows in Settings: Select, Enable/Disable, Reload (same-ID, same-version/downgrade confirm), Remove, Show in Explorer, copyable diagnostics. Reload/Remove of the Character currently on stage waits until Idle. Imported GLBs load through Tauri's asset protocol scoped to the managed characters directory.

Spider-Man is still debug-only. Standing orientation leftover is unchanged.

## Do not reopen

Overlay placement, Pomodoro, random skip-and-reschedule, Vite 32GB GLB scan, engine-wide up-axis, Spider-Man swing/orientation, Capability language, macOS parity, CLI executable, Character Creator UI.

## Required reading

- `Docs/CHARACTER_PACKAGE_FORMAT_0.md`
- `Docs/adr/0014-managed-character-package-import.md`
- `docs/handoff/2026-09-07_01-41_phase-3-start.md`

## Suggested skill

- `diagnosing-bugs` — if Import copy, Manifest rejection, asset loading, or Reload regresses Appearances
