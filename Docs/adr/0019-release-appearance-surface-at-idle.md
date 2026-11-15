---
status: accepted
date: 2026-11-10
---

# Release the Appearance surface at Idle

Aside can be a moment late, and a hidden Appearance surface still holds its memory. A running Pomodoro prepares that surface during the last 2 seconds of the interval, shows the Character when the interval finishes, and destroys the surface when the visit returns to Idle. The tray, the timer, and Settings stay. Random visits and **Make an appearance** have no earlier moment, so they start when their Trigger is due.

The first frame of the Character on the Stage may take 1–2 seconds from the Trigger. If it is still missing at 2 seconds, the visit is a Missed Appearance for every Trigger, including a tray click. The diagnostic log records the miss. The tray still shows the next Ready state. A missed random due does not count toward the daily cap. The Pomodoro interval still completes. A Missed Appearance is not Snooze.

Keeping the surface hidden was rejected because hiding it does not release that memory. The 2026-10-21 dev sample stayed near 370 MB while hidden. Creating the surface only when a Pomodoro Trigger fires was rejected because the finish time is already known, so those 2 seconds can be spent before the interval ends. Showing a late visit, or keeping the surface for the rest of the process after one miss, was rejected because a late Character is a missed visit and one slow start would hold the memory until quit.

## Consequences

- This is not built. On 2026-11-15 a clean Windows 11 VM, the unsigned installer, idle before any visit: `aside.exe` 26 MB working set, WebView 335.1 MB working set (121.4 MB private), 0.016s CPU over the next second. The hidden surface is not small, so this decision stands. Show-to-first-frame time and the hidden-after-visit sample are still unmeasured.
- A surface that was only partly created is destroyed with the miss, so Idle does not keep it.
- Scout's model is about 1.1 MB. The slow planning figures in `Docs/research/Performance.md` assume a 30–150 MB model and are the wrong estimate for this budget.
