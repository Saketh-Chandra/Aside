# Aside handoff — Grill Phase 4, implement it, then resume testing

## Next-session objective

The user is leaving Phase 3 with the clean-machine gate parked, and wants the next session to open Phase 4. Do that in this order:

1. Grill the Phase 4 slice with the user before writing behavior.
2. Implement only what that grill settles.
3. After that implementation, resume the parked testing.

Do not start the implementation in the same breath as the grill. Do not build ADR-0018. Do not add the public control CLI. That CLI stays after Phase 4. It is not `aside-character`.

## Order for the next session

1. **Grill first.** Call the grilling skill and the domain-modeling skill, in that pairing (`grill-with-docs`). The decision to grill is whether Phase 4 may start while the Phase 3 exit gate is still open, and which Phase 4 slice is actually in play. The written gate is in `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md` under Phase 3. Phase 4 in that plan is stabilization from real alpha use, not a new platform. The user has already said the clean-machine pass stays backlog until after the Phase 4 implementation. The grill has to settle scope, what "done" means for that slice, and what stays out (ADR-0018, the public CLI, the character validator). Record a term in `CONTEXT.md` only when the grill resolves one. Offer an ADR only when the domain-modeling skill's three tests are met.

2. **Implement that slice.** Stay inside the grilled scope. The Appearance lifecycle just landed is the baseline to keep: Idle does not hold the Appearance surface, a Pomodoro prepares it in the last 2 seconds, any other Trigger creates it when due, and a miss at 2 seconds is a Missed Appearance. Contract: `Docs/adr/0019-release-appearance-surface-at-idle.md`.

3. **Then resume testing.** The user deferred this until after the Phase 4 work. It is the rest of the Phase 3 exit gate, plus a look at the placement fix below. Checklist for an invited person: `Docs/ALPHA.md`. Idle-before-visit numbers and the method: `Docs/research/2026-11-15_windows-vm-idle-memory.md`. Still unmeasured there: time to the first frame, and memory after a visit ends. One Windows machine and one Mac that have never had a dev build. The Mac `.app` or `.dmg` is built on a Mac. A dev machine does not count.

## Placement fix, not committed yet

`src-tauri/src/overlay.rs` is modified and uncommitted. The user said they would commit it. Confirm that commit is on `dev` before the grill. If it is still dirty, do not discard it.

**Make an appearance** (Stage right) was pinning the overlay with logical 480×420 times the monitor scale instead of the window's real outer size. On a small or high-DPI display the origin sat on the top edge and the Character's body fell off the screen. Placement now uses the outer size, in the same pixels as the work area, shrinks to fit when larger, then docks. Stage right stays the right edge, vertically centered. The rest offset was left as it is. Overlay tests for this are in `src-tauri/src/overlay.rs`. Seeing it on a machine is part of the resumed testing, not a reason to reopen the fix first.

## Already landed

Do not restart these.

- Folder Import, Scout as the Built-in Character, Manifest Format 1, Fox and Spider-Man as debug-only.
- Debug control CLI, debug-only (`debug_assertions`). Command names are the protocol the later public CLI will keep: `appearance`, `send-away`, `random`, `work-complete`, `break-complete`. The unsigned build does not listen. A second release launch exits.
- Alpha notes, privacy, licenses, diagnostic log. `Docs/ALPHA.md`.
- ADR 0019 is implemented on `dev` at `b05b5b4`. Idle launch on the clean Windows VM no longer keeps an Appearance WebView (`aside.exe` about 12.5 MB, no WebView process for Aside). The earlier unsigned sample that kept the window is the 335 MB figure in the research note.
- ADR-0018 is accepted and not built. `Docs/adr/0018-settings-authored-package-and-line-catalog.md`. Format 1 remains the shipping contract.

## Suggested skills

- `grilling` and `domain-modeling` — call both at the start, before any Phase 4 edit. The grill-with-docs skill is the pairing.
- `diagnosing-bugs` — when the resumed testing, the placement, a visit, or the idle memory misbehaves. Call it before changing runtime code.
