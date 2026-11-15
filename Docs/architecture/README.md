# Agent Docs

Start with:

1.  `../handoff/2026-10-21_08-57_phase-3-exit-gate.md` --- current
    boundary: Phase 3 exit gate. Debug control CLI is in. O-001 is accepted in ADR 0019 and is not built.
2.  `../adr/0018-settings-authored-package-and-line-catalog.md` ---
    accepted decision, not yet built and not the alpha slice.
3.  `../adr/0017-capability-selects-scene-variant.md` --- Aside selects a
    published Scene variant. Format 1 replaces Format 0.
4.  `../CHARACTER_PACKAGE_FORMAT_1.md` --- current Import contract.
5.  `../adr/0016-scout-built-in-character.md` --- Built-in Character identity.
    Silhouette: `../research/scout-reference.jpg`.
6.  `../../CONTEXT.md` and `../ASIDE_NAMING_SYSTEM.md` --- canonical domain
    and product language.
7.  `ARCHITECTURE_DECISIONS.md` --- accepted decisions and open
    questions.
8.  `../adr/` --- standalone ADRs when a decision is hard to reverse.
9.  `PROJECT_CONTEXT.md` and `CODING_AGENT_HANDOFF.md` --- original product
    context and early implementation history.

Format 1, Import, Scout, and macOS parity are closed. ADR-0018 records
Settings-authored Packages and the Line catalog. Do not build that in the
alpha slice. The debug control CLI is in. O-001 is accepted in
[ADR 0019](../adr/0019-release-appearance-surface-at-idle.md) and is not built. Alpha notes and the diagnostic log
are in. The user installs the clean machines last. The Mac artifact is
built on a Mac.
A later public CLI, with those same commands, is how other applications
ask Aside to make a visit. It is not the `aside-character` validator.
