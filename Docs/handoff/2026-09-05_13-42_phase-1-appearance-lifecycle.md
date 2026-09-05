# Aside handoff — Phase 1 Appearance lifecycle

## Status

Phase 1 lifecycle is implemented. On 2026-09-05 the user verified Windows tray interaction, including a rapid 4–5 run soak of **Make an appearance** immediately followed by **Send them on their way**. Dismissal was immediate each time. Automated TypeScript and Rust checks had already passed.

Still unrecorded: Quit during an Appearance, click-through against desktop apps, mixed-DPI placement, and show-to-first-frame time. Windows Task Manager samples for idle vs Appearance RAM are recorded below.

## What landed

- Rust owns `Idle | Presenting | Cancelling` with Appearance IDs (`src-tauri/src/appearance.rs`).
- Tray menu: Make an appearance / Send them on their way / Quit.
- Overlay starts hidden, is click-through while shown, and hides indefinitely after complete/cancel/fail.
- React listens for `appearance://start` / `appearance://cancel`, validates with Zod, mirrors UI state in Zustand, and reports terminal outcomes through typed commands.
- Fox fixture uses a character manifest, cancellable Scene runner, HTML speech bubble, and `AppearanceRenderer`.
- ADR-008: `Docs/adr/0008-rust-owned-appearance-lifecycle.md`.
- Audience copy follows the filmmaking glossary in `Docs/ASIDE_NAMING_SYSTEM.md`.

## Verified 2026-09-05 (Windows)

- Tray is usable while the overlay stays hidden at idle.
- **Make an appearance** plays the test Scene.
- **Send them on their way** cancels/dismisses immediately.
- Rapid start/cancel 4–5 times in one process did not wedge the tray or leave the overlay up.

## Windows Task Manager 2026-09-05 (user samples)

Task Manager rounds CPU; these are process working sets, not GPU helpers.

| Moment | `aside` | `WebView2` | CPU (both) |
| --- | --- | --- | --- |
| Before first Appearance | 0.3 MB (background) | 0 MB | 0% |
| First Appearance | 1.8 MB (Apps) | 30.7 MB | 0% |
| Second Appearance | 1.3 MB (Apps) | 25.2 MB | 0% |
| After Appearance (hidden idle) | 0.1 MB (background) | 2.2 MB | 0% |

Reading: RAF is not spinning at idle. The second Appearance did not grow RAM past the first. After hide, WebView2 dropped from ~31 MB to ~2 MB, so retaining the hidden WebView (O-001) looks cheap on this machine. 0% CPU during an Appearance is likely Task Manager rounding and/or GPU work in a process not shown here.

## Remaining Phase 1 checks

- Quit from the tray during an Appearance.
- Confirm desktop apps receive clicks through the overlay.
- Record show-to-first-frame time; treat Task Manager 0% during an Appearance as inconclusive for active CPU.

## Out of scope (Phase 2+)

- Pomodoro, random scheduling, persistence, package import
- Interactive overlay mode
- macOS parity
