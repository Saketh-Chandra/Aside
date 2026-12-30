---
status: accepted
date: 2026-11-29
---

# The public `aside` command

A release build of Aside obeys a public `aside` command. The callers are local programs acting for the person, mainly AI harnesses such as Cursor, Claude Code, and Codex. The person asks the harness to set Aside up, and the harness does it through `aside` instead of the person clicking through Settings.

Any program running as the same user on the same machine is obeyed. There is no network listener, no Settings switch, and no confirmation prompt. A program that can run `aside remove` as the person can already delete Aside's data folder as that person, so a gate would add friction without stopping anything.

`aside` reaches what a person can do in the app, and nothing beyond it: Pomodoro Start, Pause, Reset, and Snooze; Character Import, Reload, Remove, Disable, select, and authoring a Package from a GLB; settings; Line catalog sentences; diagnostic-log export; and Quit. The public visit commands are `appearance`, the tray's **Make an appearance**, and `send-away`. `random`, `work-complete`, and `break-complete` stay debug-only, because no release control fires those Triggers. A harness cannot fake a Pomodoro completion or a random visit.

The harness builds a Character, and Aside installs it. The harness fetches the model, assigns the Clips, and writes the Package folder. `aside` checks that folder with the same validator Import uses, then Imports it. Checking works while Aside is closed. This one tool replaces the separate `aside-character` validator that earlier documents planned. Aside does not download anything.

A command that needs the running Aside starts Aside when it is closed, then runs. Every command sets an exit code: 0 when it worked, 1 when it ran and failed, 2 when the command line was wrong. A visit reports whether it appeared, was missed, or was blocked by Snooze. Import and checks return the validator's diagnostics, so a harness can fix a Package and retry.

A person reads the output, so readable text is the default, in the style of Bun: a summary line, counted sections, `- ` bullets, `key: value` lines, and `error:` and `warning:` prefixes. Failures go to stderr. Colour appears only on a console, not in a file or pipe unless `FORCE_COLOR` asks for it, and `NO_COLOR` turns it off. `--json`, anywhere on the line, prints the structured outcome on stdout instead, failures included, because a harness needs the diagnostics to retry. The skill always passes `--json`. The text may be reworded for people; the JSON is the contract. Every command answers `--help`, and `aside --version` names the build a harness is talking to.

The CLI is part of the app and ships on the same version. One harness-neutral skill ships with each version, and `aside` can install it into a harness. On Windows the installer adds a `bin` folder to PATH. That folder holds `aside.cmd` and an extensionless `aside` for Git Bash and WSL, and both call the one `aside.exe` in a command mode that opens no window. That is the layout VS Code uses for `code`. On Mac, a "Set up the `aside` command" step in Settings links `/usr/local/bin/aside` behind a password prompt. First-run onboarding reuses that step when it exists ([ADR 0022](0022-first-run-onboarding.md)). The next unsigned build ships the CLI.

## Rejected

- Aside downloads a model from a URL the harness sends. Aside would take on untrusted downloads and still have to guess which Clip is idle, talk, and the entrance.
- Harnesses edit Aside's installed Packages or settings file directly. That skips validation, which keeps a failed Reload from replacing a working Package.
- Harnesses add new behaviour such as Scenes, Capabilities, or overlay code. That is the Scene Studio ([ADR 0021](0021-scene-studio.md)), which adds its own `aside` commands later.
- An opt-in switch in Settings, or a prompt in Aside for destructive commands. Both cost every harness user setup or stalls and do not stop a program that can edit Aside's files.
- Keeping all five debug visit names public. `random`, `work-complete`, and `break-complete` would let a harness fire Pomodoro and random lines and Tags with nothing behind them.
- A separate `aside-character` validator, or a CLI downloaded apart from the app. The app, the CLI, the validator, and the skill would drift across versions.
- Failing when Aside is closed. An unattended setup would stop at its first step.
- JSON as the default output, with a flag for people. A person's first `aside help` would be one escaped line, and a person never reads the skill that names the flag.
- Choosing text or JSON by detecting a terminal. On Windows, harness shells run in pseudo-terminals and Git Bash looks like a pipe, so agents would get text and people would get JSON.
- `aside.com` next to `aside.exe`, or a console `aside.exe` that hides its window. The first looks like legacy DOS and puts the app folder on PATH. The second flashes a console window on every launch.

## Consequences

- A release build now listens for commands. The single-instance rule stays: a second interactive launch with no command asks the running instance to reveal Settings (or Onboarding if setup is incomplete) and exits, while `--autostart` and `--no-onboarding` exit silently.
- A prototype must confirm that the windowed `aside.exe` returns output and exit codes through `aside.cmd`. If it does not, Windows ships a second, console program at `bin\aside.exe` instead of the launchers. The command name, the skill, and the outcome format do not change.
- `appearance`, `send-away`, `import <folder>`, and `quit` keep their names. The build session names the rest.
- `.cursor/agents/command-eval.md` checks the public `aside` command. Ask whether to run on the personal system or the Cursor Windows cloud VM unless the request already named the machine. Earlier `CHARACTER_PACKAGE_FORMAT_1.md` drafts named a future `aside-character` CLI. Import and check now go through `aside`.
- A Trigger that means "an app asked for a visit," with its own Dialogue key, is later work. Until then, a harness's `appearance` is the same Trigger as the tray's **Make an appearance**.
