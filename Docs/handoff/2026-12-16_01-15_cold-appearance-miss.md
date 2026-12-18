# Aside handoff — first Make an appearance after a gap can miss

## Next-session objective

Look at this when there is time. Do not change the 2-second budget or the Idle surface rule until the cause is confirmed. Contract: [ADR 0019](../adr/0019-release-appearance-surface-at-idle.md).

## What was seen

On the clean Windows 11 VM, in PowerShell, `aside appearance` right after a gap printed:

```
error: The Character did not reach the Stage in time. The visit was missed.
```

The next `aside appearance` in the same run printed `The Character made an appearance.` Repeating it quickly kept succeeding. A later `aside appearance --json` after another gap returned `{"visit":"missed","exitCode":1}`.

`aside appearance` is the same Trigger as the tray's **Make an appearance**. This is not a CLI text bug. The readable output is reporting a Missed Appearance.

## Why it is plausible

[ADR 0019](../adr/0019-release-appearance-surface-at-idle.md) destroys the Appearance surface at Idle and creates it again when a visit starts. A Pomodoro and a random visit that is still ahead get the last 2 seconds to prepare that surface. **Make an appearance** has no earlier moment, so the whole cold start has to finish inside 2 seconds. The ADR rejected lengthening that budget.

On the dev PC, `diagnostic-log.txt` shows warm repeats at about 0.25 seconds and the first visit after a gap at 0.9–1.1 seconds. The VM has no GPU and is slower, so a cold start there can pass 2 seconds while a warm repeat still fits. That log was not read on the VM. `ASIDE_VM_PASSWORD` was unset, so the timings were not measured there.

## How to confirm

After a few minutes idle, choose **Make an appearance** from the tray. If that misses too, the CLI is not the cause. Then read the tail of the diagnostic log:

```
Get-Content "$env:APPDATA\com.saketh-chandra.aside\diagnostic-log.txt" -Tail 15
```

A miss line names the Trigger and says the Character was not on the Stage within 2 seconds. A first-frame line names the elapsed time.

## Ranked guesses

1. A cold surface on the VM takes longer than 2 seconds. The log would show a miss after each gap, and a tray click after the same gap would miss too.
2. Aside was closed, and the command started it. Startup work would slow only that first surface.
3. Creating the surface blocks the main thread, so the page's ready signal is handled late. Times would sit just over 2 seconds even when the page loaded quickly.

## Suggested skill

- `diagnosing-bugs` — call it before changing the visit, the surface, or the budget. Build a loop that goes red on a cold `appearance` and green on the warm repeat.
