---
status: accepted
date: 2026-12-31
---

# Multi-monitor Stage placement in physical virtual-desktop coordinates

Aside places the Stage using physical virtual-desktop coordinates from `monitor.work_area()` and `window.set_position(PhysicalPosition)`, sizing the overlay against the **destination** Display's scale factor rather than the source window's `outer_size()`. Early `PROJECT_CONTEXT.md` notes assumed logical desktop coordinates, but Tauri 2.11 / `tao` 0.35 converts `LogicalPosition` using the window's *current* (source) Display scale factor; moving a hidden `480×420` window from a 100% primary Display to a 150% left-hand Display positioned it for `480px` width before `WM_DPICHANGED` expanded it to `720px`, clipping Scout off the right edge.

## Decisions

- **Coordinate pipeline:** Compute overlay physical size as `480×420 × target.scale_factor()`, aspect-fit inside `target.work_area()`, move while hidden with `PhysicalPosition`, and re-verify/re-place on `ScaleFactorChanged` (while the Three.js renderer updates canvas size and `pixelRatio` on resize/DPR changes).
- **Display selection policy:** Default to `primary`, with selectable modes `primary`, `cursor` (Follow cursor), and `specific` (pinned Display).
- **Follow cursor lookup:** Test `cursor_position()` directly against each connected Display's physical rectangle rather than relying on `monitor_from_point()`, which historically mixed logical/physical coordinates across Windows and macOS in Tauri 2.11. Lock the chosen Display for the duration of an Appearance so Scout never jumps mid-line.
- **Disconnect handling:** Keep a pinned Display saved when it disconnects and temporarily fall back to the primary Display so Scout returns automatically on reconnect. If the active Display disconnects mid-Appearance, re-place onto the primary Display.
- **Display identity:** Persist a composite key (OS name plus physical origin, size, and scale) so pins survive dock/undock cycles better than a raw index or name alone. The CLI accepts either a 1-based index from `aside displays` or a composite key.
- **Session & one-shot overrides:** `aside --display <target>` applies for the running process and `aside appearance --display <target>` applies for one Appearance without mutating saved Settings. Unknown explicit targets fail loudly instead of silently falling back. Profile isolation (`--profile`) is deferred to a separate slice.

## Considered Options

- **Logical coordinates for placement:** Rejected because Tauri 2.11 / `tao` 0.35 converts logical positions using the source window scale, breaking mixed-DPI moves.
- **Source `outer_size()` before move:** Rejected because a window moving from 100% to 150% is placed for 100% width and overflows after DPI scaling.
- **Create overlay directly on target Display with logical `x`/`y`:** Rejected as the sole mechanism because prewarmed overlays (`prepare_overlay`) still cross Displays in Follow cursor mode, and create-time logical coordinates are inconsistent on mixed-DPI virtual desktops.
- **Reset pin or skip Visit on disconnect:** Rejected because resetting frustrates laptop dock/undock workflows and skipping silently drops health and Pomodoro Reminders.
