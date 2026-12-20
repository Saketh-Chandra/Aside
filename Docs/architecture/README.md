# Agent Docs

Start with:

1.  `../handoff/2026-10-21_08-57_phase-3-exit-gate.md` --- current
    boundary: Phase 3 exit gate. Debug control CLI is in. O-001 is accepted in ADR 0019 and is built.
2.  `../adr/0025-personal-reminders.md` --- accepted and
    built. Personal reminders with the person's text, a local time, and
    Recent visits named by that text. Manifest Format 4 stays unchanged.
3.  `../adr/0024-schedules-and-reminders.md` --- accepted and
    built. Water and take-a-break Reminders, Away, Visit outcomes, and
    Recent visits. Format 4 adds Dialogue keys for those two Triggers.
    Format 1, 2, and 3 stay valid.
4.  `../adr/0020-visit-waits-for-whole-plays.md` --- accepted and
    built. A visit waits for whole Plays. Format 3 records the counts.
    Format 1 and 2 stay valid.
5.  `../adr/0018-settings-authored-package-and-line-catalog.md` ---
    accepted and built. Format 1 stays valid. Dialogue lists are format 2.
6.  `../adr/0017-capability-selects-scene-variant.md` --- Aside selects a
    published Scene variant. Format 1 replaces Format 0.
7.  `../CHARACTER_PACKAGE_FORMAT_1.md` --- current Import contract.
    Format 4 is `../CHARACTER_PACKAGE_FORMAT_4.md`.
8.  `../adr/0016-scout-built-in-character.md` --- Built-in Character identity.
    Silhouette: `../research/scout-reference.jpg`.
9.  `../../CONTEXT.md` and `../ASIDE_NAMING_SYSTEM.md` --- canonical domain
    and product language.
10. `ARCHITECTURE_DECISIONS.md` --- accepted decisions and open
    questions.
11. `../adr/` --- standalone ADRs when a decision is hard to reverse.
12. `PROJECT_CONTEXT.md` and `CODING_AGENT_HANDOFF.md` --- original product
    context and early implementation history.

Format 1, Import, Scout, and macOS parity are closed. ADR-0018 is built:
Settings can author a Package from a GLB, and the Line catalog speaks when
Dialogue for the Trigger is empty. Format 1 stays valid. Dialogue lists are
format 2. The debug control CLI is in. O-001 is accepted in
[ADR 0019](../adr/0019-release-appearance-surface-at-idle.md) and is built.
[ADR 0020](../adr/0020-visit-waits-for-whole-plays.md) is accepted and
built: a visit waits for whole Plays. Format 3 records the counts. Format 1
and format 2 stay valid and mean one entrance Play, one talk Play, and no
idle hold. Alpha notes and the diagnostic log
are in. The user installs the clean machines last. The Mac artifact is
built on a Mac.
The public `aside` command is accepted in
[ADR 0023](../adr/0023-public-aside-command.md) and is built. Local
programs and AI harnesses use it to set up Aside and ask for a visit. It
also checks Packages, replacing the planned `aside-character` validator.
[ADR 0024](../adr/0024-schedules-and-reminders.md) is accepted and built:
water and take-a-break Reminders, Away, Visit outcomes, and Recent visits.
Format 4 adds Dialogue keys for those two Triggers. Format 1, 2, and 3 stay
valid.
[ADR 0025](../adr/0025-personal-reminders.md) is accepted and built:
Personal reminders with the person's text, a local time, and Recent visits
named by that text. Manifest Format 4 stays unchanged.
