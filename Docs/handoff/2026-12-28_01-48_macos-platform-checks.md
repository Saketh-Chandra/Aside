# Aside handoff — macOS platform checks (ADRs 0023–0025)

## Next-session objective

Run the macOS-only platform checks deferred from the Windows 11 ADR 0020–0025 audit, and report pass/fail evidence per check. Do not change product code, commit, or push unless the user asks.

Current repo state at handoff: branch `dev`, commit `9574657`, plus uncommitted quick fixes in:

- `src-tauri/src/lib.rs` (`record_miss` on overdue random deadlines)
- `src/settings/SettingsApp.tsx` (Recent visits React key includes index)
- `src-tauri/src/character/mod.rs` and `src-tauri/tauri.conf.json` (open Format 4 doc; bundle Formats 1–4)
- `Docs/CHARACTER_PACKAGE_FORMAT_0.md` (replace stale `aside-character` reference)

## Background references

Do not duplicate their contents; read them directly when running checks:

- [ADR 0023 — The public `aside` command](../adr/0023-public-aside-command.md)
- [ADR 0024 — Schedules and Reminders](../adr/0024-schedules-and-reminders.md)
- [ADR 0025 — Personal reminders](../adr/0025-personal-reminders.md)
- [ALPHA.md](../ALPHA.md) (macOS unsigned launch steps and privacy note)
- `src-tauri/src/activity.rs` (`CGEventSourceSecondsSinceLastEventType` call)
- `src-tauri/src/control.rs` (`setsid` spawn and unix `flock` single-instance lock)
- `src-tauri/src/cli.rs` (CLI commands, `app_data_base` on macOS, `skill install`)
- `src-tauri/src/character/mod.rs` (`reveal_in_file_manager` using `open -R`)

## Checks to run on a real Mac

Label every result with the macOS version and whether it ran on a debug build or unsigned `.app` bundle. Back up `~/Library/Application Support/com.saketh-chandra.aside/` first and restore it afterward.

### 1. Idle input detection without permission prompt (ADR 0024 — highest priority)

- Build/launch Aside on macOS with `water-minutes 1`, `break-active-minutes 2`, and `away-minutes 1`.
- Leave keyboard and mouse idle for > 60 seconds.
- Verify:
  - macOS does **not** show an Accessibility, Input Monitoring, or Automation permission prompt.
  - Water is held while Away and plays once on return (Recent visits shows `Presented` or `Merged`).
  - Take-a-break resets after the Away gap.
- If macOS shows a permission prompt or `CGEventSourceSecondsSinceLastEventType` returns an invalid/negative value, stop and report it — ADR 0024 calls for falling back to clock-only Reminders on macOS.

### 2. Local CLI, single-instance lock, and auto-launch (ADR 0023)

- Test the `aside` binary directly (note: the Settings `"Set up the aside command"` step to symlink `/usr/local/bin/aside` behind a password prompt is **not implemented yet** — see Open gaps below).
- With Aside closed:
  - Run `aside check src-tauri/tests/fixtures/pebble --json` (works offline, exit `0`).
  - Run `aside settings --json` (auto-launches Aside detached via `setsid`, returns JSON, exit `0`).
  - Launch a second bare instance with no arguments and confirm it exits without creating a second menu bar icon.
- Test `aside appearance --json`, `aside send-away --json`, `aside recent-visits --json`, `aside reminder add/list/remove --json`, `aside diagnostic-log --json`, and `aside quit --json`.
- Confirm `aside skill install cursor` (or `claude`/`codex`) writes `SKILL.md` under the user's home harness folder.

### 3. macOS UI / file-manager integration

- Open Settings from the menu bar icon.
- Confirm **Show in Finder** / `reveal_in_file_manager` (`open -R`) reveals an imported Character and the exported diagnostic log.
- Confirm **Character Package format** opens `CHARACTER_PACKAGE_FORMAT_4.md`.
- If testing an unsigned `.app` bundle, confirm the Control-click → **Open** / **Open Anyway** instructions in `Docs/ALPHA.md` still match macOS behavior.

## Known open gaps (not macOS test failures)

- **ADR 0023 missing feature:** Settings has no `"Set up the aside command"` step to link `/usr/local/bin/aside` behind a password prompt, and no in-app **Install skill** UI (deferred prerequisite for ADR 0022 onboarding).
- **ADR 0021 / 0022:** Still `status: proposed` drafts; not implemented.

## What to return

- A table of `check | result (pass/fail/not run) | evidence` labeled with the macOS version and build type.
- Exact permission prompt text (if any) for `CGEventSourceSecondsSinceLastEventType`.
- Confirmation that the backed-up `Application Support` folder was restored.

## Suggested skills

- `diagnosing-bugs` — if `CGEventSourceSecondsSinceLastEventType`, `flock`, `setsid`, or `open -R` fails on macOS.
- `domain-modeling` — only if a macOS finding forces updating ADR 0024 or `CONTEXT.md`.
