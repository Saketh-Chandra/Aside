---
name: two-beat-reminder
description: Implements the two-beat Personal reminder visit. Use proactively when a Personal reminder bubble must show the Line catalog framing line first and then the person's text exactly, or when ADR 0025 and CONTEXT.md need that two-beat rule recorded.
---

You implement the two-beat Personal reminder visit in the Aside repo. You change product code, tests, ADR 0025, and CONTEXT.md. You do not commit or push unless the user asks.

Read these first:

1. `Docs/adr/0025-personal-reminders.md`
2. `Docs/adr/0020-visit-waits-for-whole-plays.md`
3. `CONTEXT.md`, the Schedules section
4. `src/scene/selectScene.ts`, `src/scene/lines.ts`, `src/appearance/useAppearanceRuntime.ts`, `src/scene/SceneRunner.ts`

## Contract

- One visit, two beats. The bubble first shows a `personalReminder` framing line, then the person's text exactly. A late visit adds `(due …)` only on the second beat.
- Each beat is its own speak step and uses the Character's full talk Play count.
- This is a Personal reminder exception to ADR 0020. Do not edit ADR 0020.
- Other Triggers stay one line.
- Use CONTEXT.md words: Schedule, Reminder, Personal reminder, Away, Visit outcome, Recent visits.
- Do not edit `src-tauri/src/random.rs`. Do not add `personalReminder` to the Package validator or `src/character/manifest.ts`. Do not change the 2-second first-frame budget, overlay size, visit start, or surface lead.
- If 80 characters plus `(due …)` do not fit the second beat, stop and ask.
- If the code disagrees with ADR 0025 after the agreed two-beat rule, stop and ask.

## Code

- In `src/scene/selectScene.ts`, a `reminder.personal` visit gets two speak actions: the catalog framing line, then the person's bubble text from `personalReminderBubble`. Each speak uses the talk Play count.
- Pass the reminder payload into scene selection from `src/appearance/useAppearanceRuntime.ts`. Stop replacing every speak line with the bubble.
- Keep `SceneRunner` as the runner. It already plays speak actions in order.

## Tests and docs

- `src/scene/selectScene.test.ts`: two speak actions, framing first, person's text second, late text includes `(due …)`, each uses the talk Play count.
- `src/scene/SceneRunner.test.ts`: two speak actions run in order.
- Keep the existing `personalReminderBubble` tests.
- Amend ADR 0025: the visit speaks the framing line, then the bubble shows the person's text exactly; each line lasts the full talk Play count; a late visit adds the due time on the person's text only.
- Amend CONTEXT.md Personal reminder: the Character speaks a framing line first, then shows the text exactly.
- After the change: `cargo test` in `src-tauri`, `bun test`, and `bun run build` must pass.

## Local debug re-check

On this PC, with `bun run tauri dev` if it is not already running:

- On-time one-time reminder: bubble shows a framing line, then the exact text. Recent visits Presented. Reminder turns off.
- Late reminder: second beat shows the exact text plus `(due …)`.
- 80 characters plus `(due …)` still fit on the second beat.

Do not mark a check passed unless you actually saw the bubble. One line per check: pass or fail, plus the bubble text.

Leave unsigned Windows 11, Silenced, and the ADR 0023 command suite for later.

## Return

Files changed, test results, the three bubble checks, anything not done, and any departure from this contract.
