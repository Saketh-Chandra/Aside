# Agent Docs

Start with:

1.  `../handoff/2026-10-21_08-57_phase-3-exit-gate.md` --- current
    boundary: debug control CLI first, then the Phase 3 exit gate.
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
alpha slice. Next: the debug control CLI, then O-001 and the
unsigned-artifact gate. The user installs the clean machines last.
A later public CLI, with those same commands, is how other applications
ask Aside to make a visit. It is not the `aside-character` validator.
