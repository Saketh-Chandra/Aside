# Aside handoff — Grill the public CLI, then write its ADR

## Next-session objective

Grill the public control CLI, then write an ADR when the decision meets the bar. Do not implement the CLI. Do not implement [ADR 0020](../adr/0020-visit-waits-for-whole-plays.md). That build is a different session: [2026-11-25_20-33_settings-discussion-then-public-cli.md](2026-11-25_20-33_settings-discussion-then-public-cli.md).

Start the grill fresh. A previous chat asked what a public command does. The user stopped that grill. No option was chosen. Do not continue that question.

The working tree is dirty. Do not discard it and do not commit it. The file list is in the ADR 0020 handoff.

## What is already written

There is no ADR for this CLI. Do not treat these notes as the decision. They are the trail the grill has to pressure-test.

- `src-tauri/src/control.rs` — debug listener only (`debug_assertions`). A second debug launch sends one line to the running process. A release build does not listen. A second release launch exits.
- Visit commands on that listener: `appearance`, `send-away`, `random`, `work-complete`, `break-complete`. They fire a Trigger. They do not move the Pomodoro clock. `import <folder>` and `quit` are also on that listener.
- Earlier notes that the later public commands stay those five visit names, and that this CLI is not the `aside-character` validator: `Docs/architecture/README.md`, `Docs/handoff/2026-11-20_19-40_phase-4-grill-then-implement.md`, `Docs/handoff/2026-10-21_08-57_phase-3-exit-gate.md`, `Docs/CHARACTER_PACKAGE_FORMAT_1.md`.
- The unsigned build does not accept those commands. `.cursor/agents/win11-vm.md`.

## Already settled elsewhere

Visit timing is [ADR 0020](../adr/0020-visit-waits-for-whole-plays.md). Do not reopen it. `Play` is in `CONTEXT.md`.

## Suggested skills

- `grilling` and `domain-modeling` — call both at the start, before any CLI edit. Grill until the decision is shared, then offer an ADR only when that skill's three tests are met. Record a term in `CONTEXT.md` only when the grill resolves one.
- `diagnosing-bugs` — call it before changing runtime code if the debug listener, a Trigger, or a release launch misbehaves. This session should not need it.
