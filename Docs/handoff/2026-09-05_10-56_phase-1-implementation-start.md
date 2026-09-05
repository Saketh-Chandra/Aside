# Aside handoff — Phase 1 implementation start

## Next-session objective

Begin Phase 1: prove the Windows Appearance lifecycle from hidden tray state through trigger, presentation, dismissal/cancellation, cleanup, and hidden idle.

The accepted roadmap is:

- `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md`

Treat only Phases 1–3 as active roadmap scope. Phases 4–5 are recorded future horizons.

## Required reading

- `Docs/README.md`
- `Docs/ASIDE_NAMING_SYSTEM.md`
- `Docs/architecture/PROJECT_CONTEXT.md`
- `Docs/architecture/CODING_AGENT_HANDOFF.md`
- `Docs/architecture/ARCHITECTURE_DECISIONS.md`
- `docs/handoff/2026-09-05_07-44_aside-overlay-threejs.md`
- `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md`

The earlier handoff contains the implemented overlay/Three.js state, verification results, limitations, and dependency versions; do not duplicate that investigation.

## Decisions settled in this session

- **Appearance** is the canonical term for one complete visible visit. “Encounter” may remain user-facing flavor for spontaneous appearances, but should not remain the lifecycle type.
- Phase 1 is Windows-first. macOS parity is a Phase 3 gate, while platform boundaries must remain clean.
- The immediate flow is a tray-owned test Appearance. Do not build Pomodoro, random scheduling, a generalized event ecosystem, package import, or creator tooling in Phase 1.
- Ambient Appearances should be click-through, with a reliable tray-level “Send away” action.
- Dialogue is short, optional, static, character-specific HTML text. No audio, TTS, AI, chat, or personality model.
- Character behavior remains declarative and bounded. Packages never execute arbitrary code or define trigger policy.
- Spider-Man is development-only. Its model-level CC BY attribution does not establish Marvel character/trademark distribution rights.
- Start persistence with versioned local files only when Phase 1 actually needs persistence. SQLite is allowed later only after file handling becomes demonstrably awkward or unreliable.

## ADR/domain-modeling status

`Docs/architecture/ARCHITECTURE_DECISIONS.md` is an existing consolidated decision log with ADR-001 through ADR-007 and open decisions O-001 through O-005. There is no standalone `docs/adr/` collection yet.

Before implementation, use the grilling/domain-modeling workflow to sharpen only Phase 1 decisions that materially affect code. In particular, resolve the minimal Appearance state machine, ownership across Rust and React, tray-to-frontend event contract, cancellation semantics, and whether click-through requires a formal interaction mode now.

Create a standalone ADR only when a decision is hard to reverse, surprising without context, and based on a real trade-off. Update the canonical glossary when terms are settled. Do not manufacture ADRs for ordinary implementation details.

## First implementation slice

Start with the smallest vertical change:

1. Launch the overlay hidden and keep the Tauri process alive.
2. Add tray actions for starting a test Appearance, sending it away, and quitting.
3. Signal React explicitly to start/cancel; remove the timed 1.4-second restore.
4. On completion or failure, stop RAF, release temporary model resources, hide indefinitely, and remain ready for another run.
5. Verify repeated runs before extracting the Scene runner, character manifest, entrance/dialogue/exit choreography, or click-through work.

Keep abstractions demand-driven. The roadmap contains the complete Phase 1 exit gate and later slices.

## Suggested skills

The next agent should call:

- `grilling` and `domain-modeling` — or the combined `/grill-with-docs` workflow — before locking Phase 1 domain and ownership decisions.
- `research` — verify the locked Tauri 2 tray, event, lifecycle, and click-through APIs against primary documentation before implementation.
- `diagnosing-bugs` — only if transparency, WebView2 input behavior, cancellation, cleanup, or repeated-run reliability fails.

