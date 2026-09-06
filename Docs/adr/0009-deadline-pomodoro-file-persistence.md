---
status: accepted
date: 2026-09-05
---

# Deadline-based Pomodoro with two versioned JSON files

Aside owns the Pomodoro clock in Rust. While the process is running, remaining time follows a monotonic clock so NTP or manual clock edits do not shorten or extend an awake interval. A UTC deadline is persisted only so restart, Quit, and OS sleep can recover against wall time. Sleep and time away still count; after resume or launch, an overdue interval completes with a 5-minute grace for one catch-up Appearance and otherwise completes silently. Completion is a transition into Ready for the opposite phase and requires an explicit Start; there is no auto-advance.

Timer code emits `pomodoro.work_completed` / `pomodoro.break_completed` Triggers and never calls the renderer. A Pending Completion is at most one, at-most-once (consumed before dispatch), dropped by Snooze, Send away, Reset, or starting the next interval, and never retried if the Appearance fails. Pause freezes remaining Pomodoro duration; Snooze only suppresses visits.

User defaults live in `settings.json`; recoverable timer/snooze/pending state lives in `timer-state.json`. Both are schema-versioned and replaced atomically. SQLite was rejected until concurrent structured state or querying makes files unreliable. Corrupt settings fall back to defaults; corrupt timer state resets to Ready Work.
