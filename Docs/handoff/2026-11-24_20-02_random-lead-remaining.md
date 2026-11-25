# Aside handoff — Commit the random lead, then the remaining list

## Next-session objective

The random-visit rule is implemented and uncommitted. Commit that, then take the remaining items below. Do not reopen the rule. Do not start with `grill-with-docs`. Do not build ADR-0018. Do not add the public control CLI. The clean-machine measurements stay parked.

## Uncommitted, do not discard

On `dev`, ahead of `origin/dev`. `git status` shows:

- `src-tauri/src/lib.rs`
- `src-tauri/src/random.rs`
- `src-tauri/src/appearance.rs`
- `Docs/adr/0019-release-appearance-surface-at-idle.md`
- `.gitignore` ignores `.cursor/TempScript/` and `.cursor/agents/win11-vm.md`

The user has not asked for this commit yet. Ask, then commit. Do not drop the `.gitignore` lines.

What the diff does, so the message can say why: a random deadline already 2 or more seconds old is rolled forward and is not a Missed Appearance. A deadline still inside that budget keeps its original due. A deadline still ahead prepares the Appearance surface for the last 2 seconds, and only when that visit would be allowed. **Make an appearance** still starts at its Trigger. Contract: `Docs/adr/0019-release-appearance-surface-at-idle.md`.

Random and appearance library tests passed in this session (`cargo test --lib random::` and `cargo test --lib appearance::` from `src-tauri`).

## Then these, in order

1. Correct the docs that still say ADR 0019 is not built. `Docs/architecture/README.md` and the O-001 section of `Docs/architecture/ARCHITECTURE_DECISIONS.md`.
2. Log a successful first frame. The diagnostic log records a miss and a failure, and says nothing when the Character arrives. Add the Trigger and the elapsed time.
3. Put a small original Character in the repo for the import check. `.characters/spider` is gitignored. Do not use Package IDs `scout`, `fox`, or `spider-man`.
4. In `Docs/ALPHA.md`, say the Windows 11 tray icon can sit behind Show hidden icons.
5. Record the 22 November idle sample and the random-miss lines in `Docs/research/2026-11-15_windows-vm-idle-memory.md`. Idle, before a visit, on the 21 November installer: one `aside.exe` in session 1, 21.2 MB working set, 2.1 MB private, no Aside WebView, 0.031s CPU over the next second. The log already showed `Aside started.` at `2026-11-21T22:47:01Z`, then Missed Appearance lines for `random.appearance` at `2026-11-21T22:47:02Z` and `2026-11-21T22:51:06Z`. Do not SSH to remeasure.

ADR-0018 and the public CLI stay out. The CLI commands, when that work starts, stay `appearance`, `send-away`, `random`, `work-complete`, and `break-complete`. It is not `aside-character`.

## Known limit, not a new task

The idle ticker is about once a second, so the random prepare can begin as late as about one second before the deadline. A cold visit can still miss. Leave that unless a later run shows the miss again.

## Already settled

Do not restart these.

- Placement is on `dev` at `313d5c5`. Stage right uses the window's real outer size.
- ADR 0019's idle release is on `dev` at `b05b5b4`. This session extends it. The extension is the uncommitted diff, not that commit.
- Phase 4 was opened with no new product behavior until a real failure. The failure was the random miss. The rule chosen is prepare for the last 2 seconds, same as a Pomodoro.
- The clean Windows checklist and the Mac `.app` or `.dmg` stay parked. A dev machine does not count. The Mac artifact is built on a Mac.

## Suggested skills

- Do not call `grilling` or `grill-with-docs` at the start. The rule is already chosen.
- `domain-modeling` — if a glossary term or a further ADR edit comes up. Call it before editing `CONTEXT.md`. No new term was resolved this session.
- `diagnosing-bugs` — if a visit, the prepare lead, or a Missed Appearance misbehaves. Call it before changing runtime code.
- The Win11 VM operator is a local agent, `win11-vm`. Use it only if the user asks to measure again. Do not put the lab password in the repo.
