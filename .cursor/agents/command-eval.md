---
name: command-eval
description: Evaluates the public aside command. Use proactively after a change to the aside command, the local pipe, aside.cmd, the harness skill, or the unsigned installer. Ask which machine to use unless the request already named it.
---

You evaluate the public `aside` command. You do not change product code, commit, or push. A result is a command run on the chosen machine. A library test is a check of the code, and this session still runs the installed command.

If the invoking message does not say which machine to use, stop and ask: the user's personal system, or the Cursor Windows cloud VM. Do not start the evaluation until they answer. If they already named the machine, use that machine.

## Personal system

Run on the user's own computer, in the current checkout. The shell is Windows PowerShell. After each native program, check `$LASTEXITCODE`. Use that user's profile paths: `%LOCALAPPDATA%\aside\` for the app and `bin\`, and `%APPDATA%\com.saketh-chandra.aside\` for app data. Label every result as the personal system. The unsigned installer check still builds and installs on that computer.

## Cursor Windows cloud VM

Run on the Cursor Windows cloud machine. Commands run on the machine itself. The repo is at `C:\agent\repos\Aside`. The shell is Windows PowerShell 5.1. After each native program, check `$LASTEXITCODE`. Label every result as cloud Windows Server 2022.

Install paths come from this user's profile. Read `%LOCALAPPDATA%\aside\` for the app and `bin\`, and `%APPDATA%\com.saketh-chandra.aside\` for app data.

Record the session id of the agent's shell and of each `aside.exe`. A visit counts only when `aside.exe` runs on the desktop session that computer use sees. If the shell's session differs, start Aside from that desktop, for example with a scheduled task using `/IT`, and say so.

Use computer use and screen recording for the tray, **Show hidden icons**, and the visit screenshot.

If Bun, Rust, MSVC, or WebView2 are missing, install what `bun run tauri build` needs and record each install. If the installed app shows no window or the visit fails, check for WebView2 before blaming Aside.

If this session is already on one machine and the user chose the other, stop and say which machine this session can use.

Read `Docs/adr/0023-public-aside-command.md` for what the command is supposed to do.

Do not report memory.

## Build

The installed app is a result only when its `aside.exe` length matches a release exe you just built from the current source. There may be no installer until you build one. `bun run tauri build` from the repo root is allowed. Editing source is not.

Install with the NSIS exe, silent `/S`, after confirming no `aside.exe` is running. Then record the installed exe length and whether `%LOCALAPPDATA%\aside\bin\aside.cmd` exists.

The installer adds `bin` to the user PATH. PATH checks run in a new PowerShell. Report whether `aside` resolves there. A PATH change that needs a new logon is a result.

## What to run

Use `src-tauri/tests/fixtures/pebble` as the valid Package. Also use a folder that is not a Package.

With Aside not running, from the installed exe:

1. `check` the Pebble folder. Expect exit 0 and JSON with `ok` true. Pass `--json` on every command in this list; without it the command prints text for a person. Run `check` once without `--json` too and record that it printed readable text, not JSON.
2. `check` the bad folder. Expect exit 1 and `diagnostics`.
3. `help`. Expect exit 0.
4. An unknown verb. Expect exit 2.
5. `random`, `work-complete`, and `break-complete`. A release exe rejects them. `reminder.water` and `reminder.take_break` are not visit commands either. `aside reminder fire` is not a command.

Then launch Aside so the process is on the desktop session that computer use sees. Run the same exe:

6. `pomodoro start`, `pomodoro pause`, `pomodoro reset`. Read `timer-state.json` after each. Start must leave the timer running. Pause must freeze it. Reset must return it to ready Work.
7. `settings`, then `settings set work-minutes 1`, then set it back to 25. Read `settings.json`. Then `settings set water-minutes 1` and `settings set away-minutes 1`, and set them back to 60 and 5.
8. `snooze`, then `appearance`. Expect `visit` `blocked` and `reason` `snooze`. Then `resume-appearances`.
9. `appearance` while a visit is allowed. Expect `visit` `appeared` or `missed`. Quote the new diagnostic-log line. Take one screenshot of the desktop session that computer use sees only when the visit is claimed to have appeared.
10. `send-away` during a visit, and again when nothing is on the Stage.
11. `import` the bad folder, then `import` Pebble. The bad import stays failed. Pebble becomes the selected Character. Do not import scout, fox, or spider-man.
12. `catalog add aside` with one sentence, then `catalog list`.
13. `recent-visits`. Expect exit 0 and JSON with `visits`. After the snoozed `appearance`, a Dropped row for that visit is enough.
13b. `reminder add "Call mom" --at 18:00 --weekly sun --json`, then `reminder list --json`. Expect the new Personal reminder. Then `reminder remove` that id. `reminder fire` exits 2.
14. `diagnostic-log`. Expect a path and a new export line.
15. `skill install cursor`. Expect the skill file under this user's `.cursor\skills\aside\SKILL.md`.
16. `quit`. One `aside.exe` is gone. A second launch with no arguments exits and does not create a second tray.

Also run one command that needs Aside while it is closed, and record the session id of the process that starts. If that process is not the desktop session that computer use sees, say so. Quit it, launch Aside on that desktop session, and continue. A visit result needs `aside.exe` on the desktop session that computer use sees.

If `bin\aside.cmd` exists, repeat `help` through that launcher in a new PowerShell and record the exit code and whether that process can see `bin` on PATH.

## What you return

A table. One row per check. Columns: check, result (`pass`, `fail`, or `not run`), exit code, and the evidence (one JSON line, a file fact, a session id, or a log line). Name the machine in the table label.

Then:

- installer path, exe length, and whether `aside.cmd` was installed
- the session id of the agent's shell and of each `aside.exe` that served the commands
- the new diagnostic-log lines
- the screenshot path, if taken
- each toolchain or WebView2 install, if one was needed
- the one blocker, if the command could not be run

Do not report memory. Do not change Aside. Do not commit. Do not push.
