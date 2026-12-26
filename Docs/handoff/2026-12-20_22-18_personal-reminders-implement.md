# Aside handoff — Build ADR 0025: Personal reminders

## Next-session objective

Build [ADR 0025](../adr/0025-personal-reminders.md). The ADR is the contract. This document is the plan. Do not reopen a decision in either ADR. If the code disagrees with one, stop and ask.

Water and take-a-break ([ADR 0024](../adr/0024-schedules-and-reminders.md)) are built and committed in `64969bb`. The user checked the basics by hand. After this slice, the user tests ADR 0024 and ADR 0025 together. So leave water and take-a-break working, and say exactly what to try for both.

Out of scope: moving the Random schedule onto the base, the [Scene Studio](../adr/0021-scene-studio.md), [onboarding](../adr/0022-first-run-onboarding.md), the [cold-start miss](2026-12-16_01-15_cold-appearance-miss.md), SQLite, and Package Dialogue keys for Personal reminders.

Vocabulary is in `CONTEXT.md` under **Schedules**: Schedule, Reminder, Personal reminder, Away, Visit outcome, Recent visits.

## Where things are today

- `src-tauri/src/reminder.rs` holds water and take-a-break: pure rules, `TickInput` in, `TickResult` out (a `ReminderTick` and `RecordedVisit` rows). Held visits after Away use `held_awaiting_surface` and `wants_surface_lead`. Extend this, not a parallel scheduler.
- `ReminderState::validated_or_default` resets everything when the schema version differs. Bumping it must migrate version 1, or water's clock and take-a-break's count reset on upgrade.
- `src-tauri/src/visits.rs` has `VisitOutcome` and `recent-visits.json`. `persist.rs` lists the state file names.
- `src-tauri/src/appearance.rs`: `AppearanceStart` is what the surface receives. It has no field for a reminder's text yet.
- Line catalog keys: `KEYS` in `src-tauri/src/catalog.rs`, `LINE_CATALOG` in `src/scene/lines.ts`, and `dialogueKeyFor` in `src/scene/selectScene.ts`. The Package validator's `DIALOGUE_KEYS` in `character/validate.rs` must **not** gain the new key.
- Settings: the Reminders and Recent visits pages are in `src/settings/SettingsApp.tsx` (search `Reminders`). Line catalog UI: `src/settings/LineCatalogSection.tsx`.
- CLI: `src-tauri/src/cli.rs` (`recent-visits`, `catalog`, and `settings` show the parse pattern), `cli_text.rs`, `cli_help.rs`, and the harness skill `src-tauri/resources/aside-skill/SKILL.md`.

## Plan

Do the steps in order. Each step ends with `cargo test` in `src-tauri`, `bun test`, and `bun run build` passing. Commit only when the user asks.

### 1. Definitions and when they come due

New `src-tauri/src/personal.rs`, pure logic.

- A Personal reminder: id, text (trimmed, 1 to 80 characters), enabled, show during Work (default true), and a repeat: once on a date, daily, weekdays, or weekly on chosen days, at a local time.
- Stored in `reminders.json` with a schema version, written with the atomic replace in `persist.rs`. Add the file name there.
- `next_due_after(reminder, after)` returns the next occurrence in local wall-clock time. Use `chrono::Local` (already available from chrono's `clock` feature) so a 9:00 reminder stays at 9:00 across daylight saving. Put the time-zone conversion behind a small function so tests can pass fixed offsets.
- Tests: each repeat kind, weekday boundaries, a date in the past for a one-time reminder, a daylight-saving change, and the 80-character limit.

### 2. Rules in the Reminder tick

Extend `reminder.rs`. Add tests for each rule.

- State: for each Personal reminder, the due time it is waiting on and whether a visit is held. Bump `REMINDER_STATE_SCHEMA_VERSION` to 2 and migrate version 1 by keeping its water and take-a-break fields.
- Due while Away, asleep, or closed: hold one visit. Later occurrences while held become Merged, and the held visit keeps the latest due time. A gap longer than `MAX_OBSERVED_TICK_MS` (sleep, quit) must still find a due time that passed during it.
- Snooze: Dropped, no catch-up. A repeating reminder moves on to its next occurrence.
- Show during Work off and Work running: wait, then play when Work ends. On: play.
- With water or take-a-break due on the same tick: the Personal reminder plays, and the other is Replaced.
- Two Personal reminders due together: one visit each, earliest due first, the next after the previous one returns to Idle.
- A one-time reminder turns itself off after its visit, whatever the outcome.
- A Pomodoro completion that is waiting still goes first, as in ADR 0024.
- `wants_surface_lead`: prepare the surface about 2 seconds before a Personal reminder's due time, and reuse `held_awaiting_surface` for a held one when the person returns.

### 3. Carry the text to the visit

- New Trigger string `reminder.personal`, next to `TRIGGER_WATER`.
- `AppearanceStart` gets an optional reminder payload: the text, the due time as local text such as `3:00 PM`, and whether it is late. Fill it only for `reminder.personal`.
- Surface: speak a framing line chosen from the Line catalog key `personalReminder`. The bubble shows the person's text exactly, followed by `(due 3:00 PM)` when late. Check that 80 characters plus the due time fit the bubble at the current width. If not, stop and ask.
- Add `personalReminder` to `KEYS` in `catalog.rs`, `LINE_CATALOG` in `lines.ts`, and `dialogueKeyFor`. Do not add it to the Package validator or `manifest.ts`. A Package that uses it stays invalid.
- Write about six default framing lines in the tone of the existing catalog. Each introduces the text, for example "Psst, one thing:". None repeats a reminder's content.

### 4. Recent visits

- Rows for `reminder.personal` carry the reminder's text as a label. Add an optional label to the row, and accept rows that do not have one.
- Settings and `aside recent-visits` show the text in place of the kind of visit.

### 5. Settings

- On the Reminders page, under water and take-a-break: a **Personal reminders** list with text, schedule summary ("Weekdays at 9:00 AM"), an on/off switch, edit, and remove, plus an **Add reminder** button.
- The form has text (80 characters, with a counter), repeat (once, daily, weekdays, weekly), the date for once, day checkboxes for weekly, the time, and **Show during Work** (checked by default).
- Tauri commands to list, add, update, enable or disable, and remove. Validation lives in Rust, and errors show next to the field.
- The Line catalog section lists the new key with a clear label, such as "Personal reminder opener," so the person can add framing lines.
- Use the existing shadcn components and copy style.

### 6. The `aside` command

- `aside reminder list`, `add`, `edit <id>`, `on <id>`, `off <id>`, and `remove <id>`, each with `--json`. Arguments: text, `--at HH:MM`, and one of `--once YYYY-MM-DD`, `--daily`, `--weekdays`, or `--weekly mon,wed`, plus `--no-work`. Follow the exit codes and outcome shape in `cli.rs`.
- No command fires a Personal reminder.
- Update `cli_help.rs`, `cli_text.rs`, the harness skill, and the `.cursor/agents/command-eval.md` checklist.

### 7. Docs

- `Docs/ALPHA.md` privacy note: Personal reminders are kept on this computer in `reminders.json`.
- `Docs/architecture/README.md`: add ADR 0025 and its status.

### 8. Verify, then hand to the user

- All automated tests and the build pass.
- With a debug build on this PC:
  - A one-time reminder 2 minutes ahead plays with its exact text, then shows as off.
  - A daily reminder due while Away plays once on return, with "(due …)".
  - The same while Snoozed shows Dropped in Recent visits, and no visit.
  - With **Show during Work** off, a reminder due during Work waits until Work ends.
  - A reminder and water due together: the reminder plays, and water is Replaced.
  - `aside reminder add "Call mom" --at 18:00 --weekly sun --json` creates it, and `aside reminder list --json` shows it.
- Tell the user it is ready for the combined test. List the ADR 0024 and ADR 0025 checks to run, and say which you already ran.

## Suggested skills

- `diagnosing-bugs` — before changing visit start, the surface lead, or the 2-second budget if a held or due reminder misses.
- `domain-modeling` — only if the build exposes a term `CONTEXT.md` does not cover.
- `command-eval` subagent — after step 6, on the unsigned build. Follow `.cursor/agents/command-eval.md` for the machine.
