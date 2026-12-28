---
name: aside
description: Set up Aside and ask it for a visit through the local `aside` command. Use when a person wants a Character installed, a Pomodoro or Snooze changed, a Line catalog sentence added, or a visit from the Character on the desktop.
---

# Aside

Aside is a local desktop app. Talk to it with the `aside` command. The command is the same on every harness. Do not edit Aside's data folder, settings file, or installed Characters by hand. Do not ask Aside to download a model.

A release build does not accept `random`, `work-complete`, or `break-complete`. Those would fire a Pomodoro or random visit with nothing behind it. `aside` cannot fire a water, take-a-break, or Personal reminder visit.

## Outcome

Pass `--json` on every command. Without it, `aside` prints text for a person, and that text may change between versions. With it, every command prints one JSON object on stdout, failures included, and sets an exit code. `exitCode` is `0` when the command worked, `1` when it ran and failed, and `2` when the command line was wrong. `ok` is true only for exit code 0. A usage error includes `usage`, the help command to read, such as `aside author --help`.

`aside --json --version` prints the version of the Aside you are talking to. `aside <command> --help` explains one command.

Import, check, reload, and author include `diagnostics`. Each diagnostic has `code`, `message`, and sometimes `remedy`. Fix the Package and run the command again.

`appearance` includes `visit`: `appeared`, `missed`, or `blocked`. `blocked` with `reason` `snooze` means Snooze is on, so the visit did not start. A missed visit did not put the Character on the Stage within 2 seconds.

## Characters

Build the Character Package yourself. Fetch the model, assign the Clips, and write the folder. Then:

```
aside check <folder> --json
aside import <folder> --json
```

`check` uses the same validator as Import and works while Aside is closed. Aside does not download the model.

To author a Package from a local GLB instead of writing the folder yourself:

```
aside clips <file.glb> --json
aside author --glb <file.glb> --name "<name>" --visit walk-on --idle <clip> --talk <clip> --entrance <clip> --json
```

Use `--visit in-place` when there is no entrance Clip. `--replace` replaces Aside's copy of the same Character and keeps its Dialogue. `reload <id> <folder> --confirm` replaces an installed Package from a folder; without `--confirm`, a same version or a downgrade returns `needsConfirmation` and leaves the installed Package in place.

`remove <id>` deletes Aside's copy and leaves the folder it was imported from. `disable <id>` keeps it installed and out of future visits. `enable <id>` puts it back. `select <id>` chooses the Character for the next visit.

## Visits and the timer

```
aside appearance --json
aside send-away --json
aside pomodoro start --json
aside pomodoro pause --json
aside pomodoro reset --json
aside snooze --json
aside resume-appearances --json
```

`appearance` is the same visit as the tray's Make an appearance. `send-away` ends the visit that is on the Stage. `pomodoro start` starts the current Work or Break, or resumes a paused interval. `snooze` suppresses Appearances until the Snooze time; completions still happen, and their visits are dropped.

## Settings, sentences, and the log

`aside settings` prints the current settings. `aside settings set <key> <value>` changes one. Keys are `work-minutes`, `break-minutes`, `snooze-minutes`, `random-enabled`, `active-start`, `active-end`, `interval-min`, `interval-max`, `daily-cap`, `cooldown`, `water-enabled`, `water-minutes`, `break-enabled`, `break-active-minutes`, and `away-minutes`. `active-start` and `active-end` are minutes from midnight. `random-enabled`, `water-enabled`, and `break-enabled` are `true` or `false`.

`aside catalog list --json` lists added Line catalog sentences and their ids. `aside catalog add <key> <sentence>` adds one, `aside catalog edit <id> <key> <sentence>` updates one, and `aside catalog remove <id>` deletes one. Keys are `testAppearance`, `workComplete`, `breakComplete`, `aside`, `water`, `takeBreak`, and `personalReminder`. `--long-work` is only for `workComplete`. `personalReminder` is a framing line; the bubble still shows the person's text.

`aside reminder list --json` lists Personal reminders. `aside reminder add "<text>" --at HH:MM` needs one of `--once YYYY-MM-DD`, `--daily`, `--weekdays`, or `--weekly mon,wed`. `--no-work` waits until Work ends. `aside reminder edit <id>` takes the same flags. `aside reminder on <id>`, `off <id>`, and `remove <id>` change one. `aside` cannot fire a Personal reminder.

`aside recent-visits --json` lists Recent visits from the last seven days, newest first. Each row has `atUtcMs`, `trigger`, `outcome`, and `reason`. A Personal reminder row also has `label`, the person's text. Outcomes are Presented, Missed, Dropped, Merged, Silenced, and Replaced.

`aside diagnostic-log` writes the diagnostic log and prints its path.

`aside quit` exits Aside.
