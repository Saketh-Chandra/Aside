---
status: accepted
date: 2026-12-20
---

# Personal reminders

A person can write their own Reminders: "Standup," "Call mom," "Deadline: tax filing." A Personal reminder is a Reminder on the Schedule base from [ADR 0024](0024-schedules-and-reminders.md). Everything that ADR says about Reminders holds unless this one says otherwise.

A Personal reminder has the person's text, up to 80 characters, and a local time. It fires once on a date, every day, on weekdays, or weekly on the days the person picks. There is no "every N minutes" option. Water already covers that shape. Times are local wall-clock times, so a reminder at 9:00 stays at 9:00 across a daylight-saving change.

The visit speaks a framing line first, such as "Psst, one thing:", then the speech bubble shows the person's text exactly. Each line lasts the Character's full talk Play count. This is a Personal reminder exception to [ADR 0020](0020-visit-waits-for-whole-plays.md): that decision keeps one line for the whole talk step, and a Personal reminder uses two speak steps. Framing lines come from the Line catalog under one key for Personal reminders. The person can add more from the Line catalog section in Settings. Packages do not get a key for this. Manifest Format 4 is unchanged.

When the person is Away, the computer is asleep, or Aside is closed at the due time, the visit is held until they are back or Aside starts. A late visit adds when it was due on the person's text only, for example "Call mom (due 3:00 PM)." The framing line stays the same. Occurrences of a repeating reminder that come due while it is held merge into one visit, which shows the latest due time. Snooze drops a Personal reminder with no catch-up visit, as it does every Reminder. A one-time reminder turns itself off after its visit, whatever the Visit outcome. Recent visits shows that outcome.

Each Personal reminder has a "Show during Work" checkbox, on for new reminders. When it is off and the reminder comes due during Pomodoro Work, the visit waits until Work ends. When it is on, the visit comes during Work.

When a Personal reminder comes due with water or take-a-break, the Personal reminder plays and the other is Replaced. When two Personal reminders come due together, each gets its own visit, the earlier due time first, each starting after the previous one ends. Recent visits names the Personal reminder by its text.

Personal reminders are kept in `reminders.json`, one more versioned file replaced in one step, like the others. [ADR 0009](0009-deadline-pomodoro-file-persistence.md) still rejects SQLite. Reopen that when Aside keeps months of history, needs questions across several files, or gets a second writer.

The Reminders page in Settings lists Personal reminders and adds, edits, turns on or off, and removes them. Under [ADR 0023](0023-public-aside-command.md), `aside` can do the same, so a harness can set up "call mom every Sunday at 6." It cannot fire one.

## Rejected

- Repeating every N minutes or hours. It overlaps with water and makes the form bigger.
- One-time reminders only. Anything weekly would have to be entered again each week.
- A per-reminder limit after which a late reminder expires. That is one more setting, and a new Visit outcome. A late visit shows its due time instead, so a stale one explains itself.
- A Dialogue key for Personal reminders in Format 4, so Characters write their own framing. It is more validator, docs, and fixture work for a line that only introduces the person's text. Line catalog framing comes first.
- A framing-line field on each reminder. The person's voice would replace the Character's again.
- Personal reminders always coming during Work, or always waiting. A meeting needs to interrupt, and "call mom" does not.
- New reminders starting with "Show during Work" off. A reminder set for an exact time usually matters.
- SQLite for reminders and settings. One writer and a few kilobytes of data do not need it, and readable files help debugging.

## Consequences

- A one-time reminder whose visit is Missed or Dropped is not shown again. That matches Pomodoro completions, which are never retried.
- A daily reminder after a week away plays once, not seven times.
- `reminder-state.json` gains held and last-due state for Personal reminders. Water's and take-a-break's state carries over instead of resetting.
- The visit carries the reminder's text and due time to the Appearance surface. The Package Dialogue path is not used for it.
