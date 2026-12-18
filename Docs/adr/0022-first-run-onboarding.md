---
status: proposed
date: 2026-11-29
---

# First-run onboarding (draft)

Draft. Nothing here is decided. It records the idea so a later grill can settle it.

Today the first launch opens no window. Aside sits in the tray, and Scout appears with no setup ([ALPHA.md](../ALPHA.md)). Onboarding would be a first-run flow that sets up the `aside` command, installs the harness skill, and walks through other settings.

The public control CLI puts its setup step in Settings: on Mac it links `aside` onto PATH, and on both platforms it can install the skill into a harness. Onboarding reuses that step. It does not replace it.

## Open questions

- Does onboarding open a window on first launch, or wait until the person opens Settings?
- Does Scout still appear with no setup, or does the first visit wait until onboarding finishes or is skipped?
- Which settings belong in it: the `aside` command, the harness skill, Pomodoro lengths, Active hours, Daily cap, picking a Character?
- Can it be skipped, and can it be reopened later?
- Does an update that adds a new setup step show onboarding again?
