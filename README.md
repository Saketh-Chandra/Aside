<div align="center">
  <img src="Docs/media/logo.png" alt="Aside logo" width="88" />
  <h1>Aside</h1>
  <p>A 3D character steps onto your screen to remind you to drink water, stand up, and walk away from your desk. Then it leaves.</p>
  <p>
    <a href="#install">Download</a> ·
    <a href="#features">Features</a> ·
    <a href="#built-for-ai-coding-agents">CLI &amp; Agents</a> ·
    <a href="#build-from-source">Build</a> ·
    <a href="Docs/README.md">Docs</a> ·
    <a href="CONTRIBUTING.md">Contributing</a>
  </p>
  <br />
  <img src="Docs/media/aside-step-aside.gif" alt="At 9 AM a developer opens Aside and adjusts water and break intervals. Scout visits during coding to suggest a sip of water. Typing resumes until Scout suggests a break. The developer finishes one line, saves, and pauses. The Aside logo returns with “Step aside. Take a moment.”" width="820" />
  <p>Time condensed. Scout’s visits were recorded with shorter intervals.</p>
  <p><a href="Docs/media/aside-step-aside.mp4?raw=true">Watch Step aside (silent MP4)</a> · <a href="Docs/media/aside-tea.mp4?raw=true">Personal reminder walkthrough (tea)</a></p>
</div>

<br />

I built Aside because passive reminders blur into the background when you are deep in work. It stores everything locally and accepts your own `.glb` characters or commands from AI coding agents.

Currently in `v1.0.0-beta.1` for Windows and macOS. Installers on [GitHub Releases](https://github.com/Saketh-Chandra/Aside/releases) are unsigned for now; code signing and Microsoft Store distribution are planned next.

## What you get

- **Away detection without keylogging.** Aside reads only OS idle time (`GetLastInputInfo` on Windows, `CGEventSourceSecondsSinceLastEventType` on macOS). Water reminders wait while you are away and merge duplicates into one visit when you return. Take-a-break counts active computer time only and resets if you already stepped away long enough for a real break.
- **No backlog ambushes.** Random visits and break nudges skip missed slots instead of dumping a queue on your screen after sleep. When cues collide, Personal reminders outrank take-a-break, and take-a-break outranks water. Recent visits keeps seven days of outcomes on disk (`Presented`, `Missed`, `Dropped`, `Merged`, `Silenced`, `Replaced`) so you can see why something did or did not appear.
- **Two-beat Personal reminders.** Your character opens with a short lead-in like "A note you asked me to bring:", then prints your exact words verbatim. Times follow local wall-clock time across DST changes, late notes show when they were due, and you can tell a note to wait until a Work interval ends.
- **Click-through visits.** You can keep typing and clicking while Scout is on screen. Aside closes the overlay window after the visit. In [one Windows 11 test](Docs/media/idle-measurement.md), Aside averaged **31.2 MB of RAM** and **less than 0.1% CPU** during a 60-second idle sample starting five seconds after the overlay closed.

## Why "Aside"?

In theatre and film, an aside is a short moment where a character turns away from the main scene, speaks to the audience, and steps back in.

That is the whole app. You keep working. A character walks onto the edge of your screen, delivers a short message, and disappears. Aside is not a dashboard, a focus app, or a chatbot.

<p align="center">
  <a href="Docs/media/settings-general.png"><img src="Docs/media/settings-general.png" width="54%" alt="Aside General settings with Scout in the live Stage preview, display placement and theme controls" /></a>
  <a href="Docs/media/onboarding.png"><img src="Docs/media/onboarding.png" width="45%" alt="The first step of onboarding introduces Scout and offers a sample visit" /></a>
</p>

---

## Features

- **Brief 3D visits.** A Character enters the Stage at a screen edge or corner, plays a short Moment, and exits back to Idle. Scout ships inside the app and is always available as a fallback.
- **First-run onboarding.** A skippable 5-step walkthrough introduces Scout, sets defaults, installs the agent skill if you want it, and handles startup options. Automatic visits stay off until onboarding finishes or gets skipped.
- **Schedules and Reminders.** Water and take-a-break Reminders pause while you are Away. Personal reminders show your own text at a local date and time. A bounded Random schedule respects Active hours, a Daily cap, and a Cooldown after you send a character away.
- **Built-in Pomodoro timer.** An optional two-phase Work/Break timer with Pause, Reset, Snooze, and tray controls ("Make an appearance", "Send them on their way"). Completing a phase triggers a visit; the next phase waits for you to press Start.
- **Character Packages and GLB authoring.** Import, validate, reload, disable, or remove Character Packages that use [Manifest Format 1](Docs/CHARACTER_PACKAGE_FORMAT.md). You can also build a Package from a local `.glb` in Settings and preview it on your desktop before saving.
- **Line catalog.** Aside ships fallback lines for any Trigger a Character Package does not write Dialogue for. Add, edit, or delete your own lines locally.
- **Themes and accessibility.** `System`, `Light`, and `Dark` themes with ordered Bayer dithering, frosted glass, and deterministic `DitherAvatar` fallbacks when WebGL is loading or unavailable. Honors `prefers-reduced-motion`, `prefers-reduced-transparency`, `prefers-contrast: more`, and `forced-colors: active`.

---

## Built for AI coding agents

The local `aside` command exists mainly for AI coding agents like Cursor, Claude Code, and Codex. Install the bundled skill with one click in Settings under CLI & skills, or during onboarding. Once installed, an agent can:

- Ask Aside for a visit (`aside appearance`) or dismiss one (`aside send-away`).
- Read animation clips from a local `.glb`, validate a folder offline (`aside check`), or build and install a new Character Package (`aside author`).
- Update schedules, Personal reminders, Line catalog entries, Pomodoro or Snooze state, and inspect seven days of Recent visits.

Pass `--json` anywhere on the command line to get one JSON object with `ok`, `exitCode` (`0`, `1`, or `2`), and `diagnostics` (`code`, `message`, `remedy`). Agents can read those errors, fix a broken Package, and retry. Release builds refuse `random`, `work-complete`, and `break-complete` so agents cannot fake timer completions or fire water, break, or Personal reminders.

<details>
<summary><code>aside</code> command reference</summary>

If Aside is closed when a command runs, it starts headless with `--no-onboarding`. On macOS, link `aside` onto `PATH` from Settings under CLI & skills, or during onboarding.

| Group | Commands |
| --- | --- |
| Visits | `aside appearance`, `aside send-away` |
| Pomodoro | `aside pomodoro start\|pause\|reset`, `aside snooze`, `aside resume-appearances` |
| Characters | `aside import <folder>`, `aside check <folder>`, `aside reload <id> <folder>`, `aside remove <id>`, `aside disable <id>`, `aside enable <id>`, `aside select <id>`, `aside clips <file.glb>`, `aside author --glb <file> ...` |
| Settings and lines | `aside settings [set <key> <value>]`, `aside catalog list\|add\|edit\|remove`, `aside recent-visits`, `aside reminder list\|add\|edit\|on\|off\|remove` |
| App | `aside diagnostic-log`, `aside skill install <cursor\|claude\|codex>`, `aside quit` |

Run `aside --help` or `aside --version` for full usage.

</details>

---

## Under the hood

- **Whole-clip animation sync.** Visits wait for full clip loops instead of fixed millisecond timers. Models stay hidden until frame 0 poses so you never catch a T-pose flash, and `SkinnedMesh.frustumCulled` is off so animated rigs do not blink out mid-move.
- **Offline Rust GLB validator.** Rust reads the binary GLB header before Three.js sees the file. It rejects external URIs, symlinks, NTFS reparse points, and hidden files. Package updates stage in `.staging`, keep a `.backup` copy, and recover if Aside crashes mid-swap.
- **Local-only IPC.** No network ports open. Windows uses a named pipe with `PIPE_REJECT_REMOTE_CLIENTS`; macOS uses a `0600` Unix socket.

---

## Install

Grab an installer from [GitHub Releases](https://github.com/Saketh-Chandra/Aside/releases) or build from source below.

Installers in `v1.0.0-beta.1` are unsigned:

- **Windows.** SmartScreen may show "Windows protected your PC." Click More info, then Run anyway. The installer adds `aside` (`aside.cmd` and Git Bash/WSL `aside`) to your user `PATH`.
- **macOS.** Gatekeeper may block the app as unidentified. Control-click `Aside.app`, pick Open, and confirm Open. If it still refuses, open System Settings, Privacy & Security, and click Open Anyway.

On Windows 11, the tray icon often lands behind Show hidden icons. After you finish or skip onboarding, Aside stays quiet in the tray or menu bar.

---

## Privacy and local data

Aside needs no account and uploads nothing. Settings, timer state, schedules, Personal reminders (`reminders.json`), seven days of Recent visits, imported Character Packages, and `diagnostic-log.txt` all stay on your computer. Aside reads how long it has been since your last keyboard or mouse input to detect Away state and discards the value. Importing a Character Package copies the folder into Aside's data directory and leaves your original folder untouched.

To debug an issue, open Settings, General, Advanced & diagnostics, and click Export log.

---

## Tech stack

- Desktop runtime: Tauri 2 and Rust
- UI: React 19, TypeScript, Tailwind CSS v4, `@base-ui/react`, Zustand, Zod
- 3D rendering: Three.js with GLB/GLTF Character Packages
- Tooling: Bun and Vite 7

---

## Build from source

Prerequisites:

- [Bun](https://bun.sh/) (tested with `1.4.4`)
- Stable [Rust](https://www.rust-lang.org/tools/install) (tested with `1.98.0`)
- [Tauri 2 prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS (WebView2 and MSVC build tools on Windows; Xcode Command Line Tools on macOS)

```bash
bun install

# Run the desktop app in dev mode
bun tauri dev

# Typecheck, tests, and frontend build
bun run check
bun test
bun run build

# Rust tests
cargo test --manifest-path src-tauri/Cargo.toml

# Build a release installer
bun tauri build
```

---

## Documentation

- [CONTEXT.md](CONTEXT.md), canonical domain glossary
- [Docs/README.md](Docs/README.md), documentation index
- [Docs/ASIDE_BRAND_CONTEXT.md](Docs/ASIDE_BRAND_CONTEXT.md), name, philosophy, and brand boundary
- [Docs/ASIDE_NAMING_SYSTEM.md](Docs/ASIDE_NAMING_SYSTEM.md), product vocabulary and code naming
- [Docs/DESIGN_LANGUAGE.md](Docs/DESIGN_LANGUAGE.md), visual tokens, window chrome, and accessibility rules
- [Docs/CHARACTER_PACKAGE_FORMAT.md](Docs/CHARACTER_PACKAGE_FORMAT.md), Character Package authoring and validation contract
- [Docs/adr/](Docs/adr/), Architecture Decision Records
- [THIRD_PARTY_ASSETS.md](THIRD_PARTY_ASSETS.md), bundled and dev-only asset credits and licenses
- [CONTRIBUTING.md](CONTRIBUTING.md), [CHANGELOG.md](CHANGELOG.md), [SECURITY.md](SECURITY.md), and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md)

---

## License

Aside is licensed under the [BSD 3-Clause License](LICENSE). Copyright (c) 2026, Saketh Chandra.

Scout, the Built-in Character, is an original Aside-owned asset (`public/characters/scout/LICENSE.md` and `blender/LICENSE.md`). Development-only fixtures live in [THIRD_PARTY_ASSETS.md](THIRD_PARTY_ASSETS.md) and stay out of production builds.
