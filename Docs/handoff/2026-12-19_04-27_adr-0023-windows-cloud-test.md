# Aside handoff — Test the public `aside` command on a Windows Cloud Agent

## Next-session objective

Run the ADR 0023 command checks on a Windows Cloud Agent and return the results table. Do not change product code. Do not commit or push. If a check fails, report it. A fix is a later session.

The contract is [ADR 0023](../adr/0023-public-aside-command.md). It is built: commit `5436ddd` on `dev`, already pushed. The CLI is `src-tauri/src/cli.rs`, the local pipe is `src-tauri/src/ipc.rs`, the Windows launchers and PATH hook are under `src-tauri/windows/`, and the harness skill is `src-tauri/resources/aside-skill/SKILL.md`.

## The checklist

Use the "What to run" and "What you return" sections of [`.cursor/agents/command-eval.md`](../../.cursor/agents/command-eval.md). Do not copy them here. Skip its machine instructions: it was written for the local Windows 11 VM over SSH. That VM's notes (`.cursor/agents/win11-vm.md`) and its scripts (`.cursor/TempScript/`) are gitignored, so the cloud clone does not have them. Do not look for them.

## How the cloud machine differs

From [Windows Cloud Agents](https://docs.grok.com/build/agents-window/cloud-agent/windows):

- The OS is Windows Server 2022 Datacenter, not Windows 11. Label every result as cloud Windows Server. It does not count as the clean Windows 11 machine in `Docs/ALPHA.md`.
- The repo is at `C:\agent\repos\aside`. The agent's shell is Windows PowerShell 5.1. After each program, check `$LASTEXITCODE`, because PowerShell keeps going after a failure.
- Preinstalled: Git, winget, Node.js, Python, CMake, and others. Rust, the MSVC build tools, and Bun are not listed. Install what `bun run tauri build` needs, and record each install. Installers elevate without a prompt.
- WebView2 may be missing on Server 2022. If the installed app shows no window or the visit fails, check for WebView2 before blaming Aside.
- Computer use and screen recording are available. Use them for the tray, **Show hidden icons**, and the session-1 screenshot that `command-eval.md` asks for when a visit appears.
- There is no SSH. Commands run on the machine itself. Record the session id of the agent's shell and of each `aside.exe`. A visit counts only when `aside.exe` runs on the desktop session that computer use sees. If the shell's session differs, start Aside from that desktop, for example with a scheduled task using `/IT`, and say so.
- Install paths come from the cloud user's profile, not the local VM's. Read `%LOCALAPPDATA%\aside\` for the app and `bin\`, and `%APPDATA%\com.saketh-chandra.aside\` for app data.
- There is no GPU. Expect a cold `appearance` to be slow.

## Build and install

1. `bun install`, then `bun run tauri build` from the repo root.
2. Install with `src-tauri\target\release\bundle\nsis\aside_0.1.0_x64-setup.exe /S`, after confirming no `aside.exe` is running.
3. The installed `aside.exe` length must match `src-tauri\target\release\aside.exe`. Record it, and whether `bin\aside.cmd` and `bin\aside` were installed.
4. The installer adds `bin` to the user PATH. The agent's current shell will not see that change. Run the PATH checks in a new PowerShell and report whether `aside` resolves there. A PATH change that needs a new logon is a result.

If the setup takes real effort, write down the steps that worked for a later `.cursor/environment.json` (`"platform": "windows"`, with `baseInstall` and `install`). Do not commit that file. Show it in the reply.

## Open issue to watch

[2026-12-16_01-15_cold-appearance-miss.md](2026-12-16_01-15_cold-appearance-miss.md): on the local VM, the first `aside appearance` after a gap returned a Missed Appearance, and the next one appeared. If that happens here, quote the diagnostic-log lines with the elapsed times. Do not change the 2-second budget.

## Suggested skills

- `diagnosing-bugs` — call it only if the user asks to chase a failure found here. This session reports; it does not fix.
