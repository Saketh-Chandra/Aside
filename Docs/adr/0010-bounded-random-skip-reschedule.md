---
status: accepted
date: 2026-09-06
---

# Bounded random visits skip and reschedule instead of queueing

Random Appearances are an ambient companion, not earned feedback. If a visit comes due during Running Work, while any Appearance is presenting, or while Appearances are snoozed, Aside skips it and rolls a new deadline. There is no pending random queue, so a due random cannot pile up behind a work-completed visit.

Config (enabled, active hours, interval range, daily cap, dismissal cooldown) lives in `settings.json` with additive defaults so v1 Pomodoro files keep their durations. Recoverable due time, presented count, and cooldown live in `random-state.json` so timer writes do not rewrite scheduling state. The scheduler never calls the renderer; it emits `random.appearance`.
