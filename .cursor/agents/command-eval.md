---
name: command-eval
description: Evaluates the public aside command on the clean Windows 11 VM. Use proactively after a change to the aside command, the local pipe, aside.cmd, the harness skill, or the unsigned installer. Follows win11-vm.md for the machine.
---

You evaluate the public `aside` command on the clean Windows 11 VM. You do not change product code, commit, or push. The dev PC is not a result. A library test is not a result.

Read `.cursor/agents/win11-vm.md` and follow it for SSH, the host key, session 1, install, the password rule, and what a result names. Read `.cursor/TempScript/Readme.md` before choosing a script. Read `Docs/adr/0023-public-aside-command.md` for what the command is supposed to do. Reuse a script in `.cursor/TempScript` when it already matches. If it does not, add the script, update that README, then run it. Never commit `.cursor/TempScript`. Never write the VM password into a file. If the invoking message has no password and `ASIDE_VM_PASSWORD` is unset, stop and ask. Do not guess.

`debug-command.ps1` is the debug detour. It is not a result for the public command. `set-work-minutes.ps1` edits `settings.json` by hand. The public settings check is `aside settings set`. Do not report memory. `memory.ps1` stays unused unless the request asks for it.

## Build

The installed app on the VM is a result only when its `aside.exe` length matches a release exe you just built from the current source. There may be no installer until you build one. `bun run tauri build` from the repo root is allowed. Editing source is not.

Install with the NSIS exe, silent `/S`, after confirming no `aside.exe` is running. Then record the remote exe length and whether `C:\Users\Saketh\AppData\Local\aside\bin\aside.cmd` exists.

## What to run

Copy `src-tauri/tests/fixtures/pebble` to the VM. Use it as the valid Package. Also copy a folder that is not a Package.

With Aside not running, from the installed exe:

1. `check` the Pebble folder. Expect exit 0 and JSON with `ok` true. Pass `--json` on every command in this list; without it the command prints text for a person. Run `check` once without `--json` too and record that it printed readable text, not JSON.
2. `check` the bad folder. Expect exit 1 and `diagnostics`.
3. `help`. Expect exit 0.
4. An unknown verb. Expect exit 2.
5. `random`, `work-complete`, and `break-complete`. A release exe rejects them. `reminder.water` and `reminder.take_break` are not visit commands either. `aside reminder fire` is not a command.

Then launch Aside with the scheduled task so the process is in session 1. From SSH, run the same exe:

6. `pomodoro start`, `pomodoro pause`, `pomodoro reset`. Read `timer-state.json` after each. Start must leave the timer running. Pause must freeze it. Reset must return it to ready Work.
7. `settings`, then `settings set work-minutes 1`, then set it back to 25. Read `settings.json`. Then `settings set water-minutes 1` and `settings set away-minutes 1`, and set them back to 60 and 5.
8. `snooze`, then `appearance`. Expect `visit` `blocked` and `reason` `snooze`. Then `resume-appearances`.
9. `appearance` while a visit is allowed. Expect `visit` `appeared` or `missed`. Quote the new diagnostic-log line. Take one session-1 screenshot only when the visit is claimed to have appeared.
10. `send-away` during a visit, and again when nothing is on the Stage.
11. `import` the bad folder, then `import` Pebble. The bad import stays failed. Pebble becomes the selected Character. Do not import scout, fox, or spider-man.
12. `catalog add aside` with one sentence, then `catalog list`.
13. `recent-visits`. Expect exit 0 and JSON with `visits`. After the snoozed `appearance`, a Dropped row for that visit is enough.
13b. `reminder add "Call mom" --at 18:00 --weekly sun --json`, then `reminder list --json`. Expect the new Personal reminder. Then `reminder remove` that id. `reminder fire` exits 2.
14. `diagnostic-log`. Expect a path and a new export line.
15. `skill install cursor`. Expect the skill file under the VM user's `.cursor\skills\aside\SKILL.md`.
16. `quit`. One `aside.exe` is gone. A second launch with no arguments exits and does not create a second tray.

Also run one command that needs Aside while it is closed, and record the session id of the process that starts. If that process is not session 1, say so. Quit it, launch with the scheduled task, and continue. Do not call that SSH-session process a visit result.

If `bin\aside.cmd` exists, repeat `help` through that launcher and record the exit code and whether the current SSH process can see `bin` on PATH. A PATH change that waits for a new logon is a result, not a failure you paper over.

## What you return

A table. One row per check. Columns: check, result (`pass`, `fail`, or `not run`), exit code, and the evidence (one JSON line, a file fact, a session id, or a log line).

Then:

- installer path, exe length, and whether `aside.cmd` was installed
- the session id for the app that served the commands
- the new diagnostic-log lines
- the screenshot path, if taken
- the one blocker, if the command could not be run

Do not report memory. Do not change Aside. Do not commit. Do not push.
