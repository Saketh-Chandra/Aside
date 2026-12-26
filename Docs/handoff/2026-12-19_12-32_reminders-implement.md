# Aside handoff — Build ADR 0024: Schedules, water, and take-a-break

## Next-session objective

Build [ADR 0024](../adr/0024-schedules-and-reminders.md). The ADR is the contract. This document is the plan. Do not reopen a decision in the ADR. If the code disagrees with it, stop and ask.

Out of scope: custom reminders, moving the Random schedule onto the base, the [Scene Studio](../adr/0021-scene-studio.md), [onboarding](../adr/0022-first-run-onboarding.md), and the cold-start miss in [2026-12-16_01-15_cold-appearance-miss.md](2026-12-16_01-15_cold-appearance-miss.md). A separate session is testing [ADR 0023](../adr/0023-public-aside-command.md) on a Windows Cloud Agent: [2026-12-19_04-27_adr-0023-windows-cloud-test.md](2026-12-19_04-27_adr-0023-windows-cloud-test.md). Do not wait for it.

Vocabulary is in `CONTEXT.md` under **Schedules**: Schedule, Reminder, Away, Visit outcome, Recent visits. Use those words in code, docs, Settings copy, and CLI text.

## Where things are today

- The ticker is `spawn_ticker` → `tick` in `src-tauri/src/lib.rs`. `tick` runs Pomodoro, then `try_dispatch`, then `tick_random`, then `reconcile_lead`. Add the Reminder tick between `tick_random` and `reconcile_lead`.
- Visits start in `start_appearance_at`. Outcomes land in `apply_budget` (first frame), `record_miss` (Missed Appearance), and `apply_terminal_report` (completed, cancelled, failed). Recent visits hooks in at those points.
- The Random schedule (`src-tauri/src/random.rs`) is the model to copy: pure logic, `now` and the local offset passed in, its own state file, unit tests with a fixed roll. Do not edit it in this slice.
- Settings: `src-tauri/src/settings.rs` (schema version 2, additive defaults, `validated_or_default`, the `settings set` key parser near line 125). CLI key names and help text: `cli_text.rs` (about line 70) and `cli_help.rs` (about line 171).
- Dialogue keys appear in four places that must agree: `DIALOGUE_KEYS` in `src-tauri/src/character/validate.rs`, `KEYS` in `src-tauri/src/catalog.rs`, the key list in `src/character/manifest.ts`, and `LINE_CATALOG` plus `dialogueKeyFor` in `src/scene/lines.ts` and `src/scene/selectScene.ts`.
- The Settings window is one page of sections in `src/settings/SettingsApp.tsx`. It has no pages yet.
- `Cargo.toml` has no platform crates.

## Plan

Do the steps in order. Each step ends with its tests passing. Commit only when the user asks.

### 1. Activity: how long since the last input

New `src-tauri/src/activity.rs` with one function that returns the time since the last keyboard or mouse input, or nothing when the platform cannot tell.

- Windows: `GetLastInputInfo` and `GetTickCount`. Add `windows-sys` under `[target.'cfg(windows)'.dependencies]` with the `Win32_UI_Input_KeyboardAndMouse` and `Win32_System_SystemInformation` features. Handle the 49-day tick wrap.
- macOS: `CGEventSourceSecondsSinceLastEventType(kCGEventSourceStateCombinedSessionState, kCGAnyInputEventType)` through a small `extern "C"` block linked to CoreGraphics. No new crate is needed.
- Other platforms: return nothing. With nothing, Away is never true and take-a-break runs on the clock. That is the ADR's fallback.
- Logic takes the elapsed input time as an argument, so tests never call the OS.
- Check by hand on this PC: print the value, leave the mouse alone, watch it grow.

### 2. Reminder logic, with no Tauri

New `src-tauri/src/reminder.rs`. Pure state and rules, unit-tested the way `random.rs` is.

- State, saved to a new `reminder-state.json` through `persist.rs`: for each Reminder, the next due time (water) or active minutes counted (take-a-break), plus whether one visit is held.
- Inputs to `tick`: now, time since last input, whether Pomodoro Work is running, whether a Pomodoro Break just completed, whether Snooze is on, whether a visit is on the Stage, and the settings.
- Rules, each with a test:
  - Away when input time is at least the Away minutes.
  - Water comes due every N minutes. While Away, a due water visit is held. Later dues while held become Merged. On return the held visit plays, and the clock restarts from that visit.
  - Take-a-break counts active minutes. An Away gap resets the count to zero. At the threshold it comes due. While Pomodoro Work is running it is Silenced and the count does not grow. A completed Pomodoro Break resets it.
  - Snooze: a Reminder due while Snooze is on is Dropped, and its clock restarts. Nothing is held for after Snooze.
  - Both due together: take-a-break plays, and water is Replaced and restarts.
  - A visit already on the Stage: the Reminder waits for Idle, then plays. A Pomodoro completion that is waiting goes first.
- Every decision returns a Visit outcome so step 4 can record it.

### 3. Wire Reminders into the app

- Two new Trigger strings next to the existing ones, in the same style: `reminder.water` and `reminder.take_break`.
- `tick_reminders` in `lib.rs`, called from `tick`. It reads `activity`, calls the logic, persists state when it changes, and calls `start_appearance_at` for a visit.
- `stage_for_trigger`: Reminders use the normal Stage, not the random one.
- Surface lead ([ADR 0019](../adr/0019-release-appearance-surface-at-idle.md)): water's next due time is known, so let `reconcile_lead` prepare the surface about 2 seconds before it, as for random. A held visit after Away cannot be predicted. When the person returns, prepare the surface first, then start the visit on the next tick, instead of starting it cold in the same tick.
- A random visit due on the same tick as a Reminder is skipped, which it already does when a visit is busy.

### 4. Recent visits

- New `src-tauri/src/visits.rs`: append a row for every Trigger, Reminders or not, with time, Trigger, Visit outcome, and reason. Keep seven days in `recent-visits.json`, and prune on write.
- Record at: `start_appearance_at` rejections (Dropped for Snooze), `apply_budget` (Presented), `record_miss` (Missed), the reminder logic (Merged, Silenced, Replaced, Dropped), and the Random schedule's own skip path for random rows.
- A Tauri command `get_recent_visits` for Settings.

### 5. Settings and its two new pages

- `settings.rs`: schema version 3. Add water enabled (true), water minutes (60), take-a-break enabled (true), take-a-break active minutes (50), and Away minutes (5). Use additive defaults so version 1 and 2 files keep their values. Validate ranges the way the existing fields do.
- `settings set` keys: `water-enabled`, `water-minutes`, `break-enabled`, `break-active-minutes`, `away-minutes`. Add them in `settings.rs`, `cli_text.rs`, and `cli_help.rs`.
- Settings window: add navigation, a sidebar or tabs. Today's sections become the first page. Add a **Reminders** page with the five settings and a short note that a long video or a meeting without typing counts as Away. Add a **Recent visits** page with the last seven days, newest first: time, kind of visit, outcome, reason.
- Use the shadcn components already in `src/components/ui`. Match the existing sections' copy style.

### 6. Manifest Format 4 and the lines

- `Docs/CHARACTER_PACKAGE_FORMAT_4.md`, written like `CHARACTER_PACKAGE_FORMAT_3.md`. Format 4 keeps everything in Format 3 and adds two Dialogue keys, `water` and `takeBreak`, each a list of sentences or a `lines` object. `longWork` stays on `workComplete` only.
- Validator: those keys are valid only on Format 4, and Formats 1–3 stay valid. Update `DIALOGUE_KEYS` handling in `validate.rs`, the TypeScript schema in `manifest.ts`, the catalog `KEYS` in `catalog.rs`, and `LINE_CATALOG` and `dialogueKeyFor`.
- Write about six default sentences for each new key in the Line catalog, in the tone of the existing ones. The Character speaks; it is not a notification.
- Settings-authored Packages: Format 3 stays the default. A Package becomes Format 4 only when water or take-a-break lines are added.
- Add a Format 4 fixture next to `src-tauri/tests/fixtures/pebble`, and validator tests for each format boundary.

### 7. The `aside` command and docs

- Add a command that lists Recent visits, with `--json`, under [ADR 0023](../adr/0023-public-aside-command.md)'s outcome format. The new settings keys from step 5 already work through `settings set`.
- `reminder.water` and `reminder.take_break` are not public visit commands. Leave them out of release, as with `random`.
- Update `src-tauri/resources/aside-skill/SKILL.md`, `cli_help.rs`, and the `command-eval.md` check list with the new keys and the Recent visits command.
- `Docs/ALPHA.md`: add to the privacy note that Aside reads the time since the last input and does not store it, and that Recent visits keeps seven days on this computer.
- `Docs/architecture/README.md`: add ADR 0024 to the list and its status.

### 8. Verify

- `cargo test` in `src-tauri`, `bun test`, and the TypeScript build.
- By hand on this PC with a debug build: set water to 1 minute and Away to 1 minute. Let water come, then step away for over a minute, come back, and see one held visit. Snooze through a due visit and see Dropped in Recent visits. Start Pomodoro Work and confirm take-a-break stays silent.
- Then hand the unsigned build to the `command-eval` subagent. It follows `.cursor/agents/command-eval.md`, and asks which machine to use unless the request already named it.
- macOS: the activity call has to be checked on a real Mac before the Mac build ships. If it needs a permission prompt, stop and ask. Do not add the prompt.

## Suggested skills

- `diagnosing-bugs` — before changing the visit, the surface lead, or the 2-second budget, if a held visit misses after Away.
- `domain-modeling` — only if the build exposes a term `CONTEXT.md` does not cover. Do not rename settled terms.
- `character-package` subagent — when adding the Format 4 fixture.
- `command-eval` subagent — after step 7, on the unsigned build. Follow `.cursor/agents/command-eval.md` for the machine.
