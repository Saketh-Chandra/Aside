# Aside handoff — Verify ADR 0025 on a Windows Cloud Agent

## Next-session objective

Finish the ADR 0025 hand checks and the ADR 0024 regression on a Windows Cloud Agent, then give the user the combined unsigned-build checklist. The implementation is already in the working tree. Do not reopen [ADR 0025](../adr/0025-personal-reminders.md) or [ADR 0024](../adr/0024-schedules-and-reminders.md). If the code disagrees with either ADR or with the [implement plan](2026-12-20_22-18_personal-reminders-implement.md), stop and ask.

Do not commit or push unless the user asks. `64969bb` (water and take-a-break) is on `dev`. Planning docs for this slice are in `275085d`. The ADR 0025 build itself is **uncommitted**.

Out of scope stays as in the implement plan: Random schedule onto the base, Scene Studio, onboarding, cold-start miss, SQLite, Package Dialogue keys, and any change to the 2-second first-frame budget.

Vocabulary is in `CONTEXT.md` under **Schedules**.

## Get the uncommitted build onto the cloud machine

`origin/dev` is `275085d`. A fresh clone does **not** contain this slice. Before any cloud check, the working tree from the local PC must be on that machine: commit and push only if the user asks, otherwise copy or otherwise transfer the uncommitted files listed below.

Uncommitted product files:

- New: `src-tauri/src/personal.rs`, `src/settings/PersonalRemindersSection.tsx`
- Rust: `reminder.rs`, `persist.rs`, `lib.rs`, `appearance.rs`, `catalog.rs`, `visits.rs`, `cli.rs`, `cli_help.rs`, `cli_text.rs`, `control.rs`
- Surface and Settings: `src/App.tsx`, `src/appearance/*`, `src/scene/lines.ts`, `src/scene/selectScene.ts`, `src/settings/SettingsApp.tsx`, `LineCatalogSection.tsx`, `ipc.ts`, `errors.ts`
- Docs and harness: `Docs/ALPHA.md`, `Docs/architecture/README.md`, `src-tauri/resources/aside-skill/SKILL.md`, `.cursor/agents/command-eval.md`

Leave `.tmp-hand-startup.png` out of any commit. Do not edit `src-tauri/src/random.rs`. Do not add `personalReminder` to `DIALOGUE_KEYS` in `character/validate.rs` or to `src/character/manifest.ts`.

## What is already done

The implement plan steps 1 to 7 are in the working tree. After step 7: `cargo test` in `src-tauri` (185 passed), `bun test` (77 passed), `bun run build` passed.

Automated coverage already includes the version 1 reminder-state migration, a due time passed during sleep or a quit, merge while held, Snooze drop, Show during Work off, collision with water, two Personal reminders due together, and a one-time reminder turning off.

On the local PC, a debug `aside.exe` was launched from the sandbox cargo target. CLI created `Call mom` (`--at 18:00 --weekly sun`) and `reminder list --json` showed it. A one-time reminder `Standup notes` at 22:52 local reached the Stage (`reminder.personal`, 0.354 seconds). Recent visits recorded Presented with label `Standup notes`. That one-time reminder then turned off. The speech bubble was **not** seen, so that check is not a pass.

Local PC leftovers, irrelevant to the cloud machine: Aside may still be running; settings were changed to `random-enabled false`, `water-enabled false`, `break-enabled false`, `away-minutes 1`; `reminders.json` still holds the two test reminders.

## Cloud machine

Follow [2026-12-19_04-27_adr-0023-windows-cloud-test.md](2026-12-19_04-27_adr-0023-windows-cloud-test.md) for how the Windows Cloud Agent differs from the local Windows 11 VM: Windows Server 2022, repo at `C:\agent\repos\aside`, PowerShell 5.1, missing Rust/MSVC/Bun until installed, possible missing WebView2, computer use and screen recording available, no SSH. Label every result as cloud Windows Server. It does not count as the clean Windows 11 machine in `Docs/ALPHA.md`.

Skip `.cursor/agents/win11-vm.md` and `.cursor/TempScript/`. They are gitignored and are not on the cloud clone.

A visit counts only when `aside.exe` runs on the desktop session that computer use sees. Record the session id of the shell and of `aside.exe`.

This session needs a debug build, as the implement plan asked, unless the user asks for the unsigned installer instead. After `bun install`, `bun run tauri build --debug --no-bundle` is enough for the debug checks. Use computer use to read the speech bubble. Do not mark a check passed unless it actually ran. One line per check: pass or fail, plus the bubble text, the Recent visits row, or the `--json` output.

Away checks need the keyboard and mouse left idle. Cursor movement is unused for CLI setup.

## Checks still to run

From the implement plan step 8, plus the user's A/B/C list:

**B, debug build**

- A one-time reminder 2 minutes ahead plays with its exact text, then shows as off. Local evidence exists for Stage, Recent visits, and off. The bubble text is still unseen.
- A daily reminder due while Away plays once on return, with `(due …)`.
- The same while Snoozed shows Dropped in Recent visits, and no visit.
- With **Show during Work** off, a reminder due during Work waits until Work ends.
- A reminder and water due together: the reminder plays, and water is Replaced.
- `aside reminder add "Call mom" --at 18:00 --weekly sun --json` creates it, and `aside reminder list --json` shows it. Already ran on the local PC; run again on the cloud build.
- 80 characters plus `(due 3:00 PM)` fit the speech bubble. If they do not, stop and ask. Do not change overlay size or the frame budget.

**C, ADR 0024 regression, same build**

- Water and Away at 1 minute.
- Step away and come back to one held visit.
- Snooze through a due water visit and see Dropped.
- Start Pomodoro Work and confirm take-a-break stays silent.
- Recent visits shows each outcome.

Also open Settings once and confirm the Personal reminders list, Add reminder form, field errors, and the Line catalog label **Personal reminder opener**.

Watch one surface detail while reading the bubble: the Character picks a `personalReminder` framing line, and `src/appearance/useAppearanceRuntime.ts` puts the person's text in the bubble. ADR 0025 says the Character speaks a framing line and the bubble shows the person's text exactly. Record what the bubble actually showed. If that disagrees with the ADR, stop and ask.

If a held or due reminder misses, or visit start, the surface lead, or the 2-second budget looks wrong, call `diagnosing-bugs` before changing those paths.

After the checks, restore any settings the cloud run changed. Then list exactly what the user should still try by hand for ADR 0024 and ADR 0025 together on the unsigned build, and say which checks already ran.

## Suggested skills

- `diagnosing-bugs` — before changing visit start, the surface lead, or the 2-second budget if a held or due reminder misses.
- `command-eval` — after the debug checks, if the user wants the public `aside` command re-run. Use the cloud-machine notes in [2026-12-19_04-27_adr-0023-windows-cloud-test.md](2026-12-19_04-27_adr-0023-windows-cloud-test.md), not the local VM SSH path. The checklist now includes `reminder add` / `list` / `remove`.
- `domain-modeling` — only if a cloud check exposes a term `CONTEXT.md` does not cover.
