---
status: accepted
date: 2026-11-10
---

# Release the Appearance surface at Idle

Aside can be a moment late, and a hidden Appearance surface still holds its memory. A running Pomodoro prepares that surface during the last 2 seconds of the interval, shows the Character when the interval finishes, and destroys the surface when the visit returns to Idle. The tray, the timer, and Settings stay. A random deadline that is still ahead uses that same 2 seconds, and only when the visit would be allowed: not during Work, not while snoozed, not past the daily cap, not during cooldown, and inside active hours. **Make an appearance** has no earlier moment, so it starts when its Trigger is due. A random deadline that is already 2 or more seconds old when Aside notices it is rolled forward. It is not a Missed Appearance, and it does not create the surface.

The first frame of the Character on the Stage may take 1–2 seconds from the Trigger. If it is still missing at 2 seconds, the visit is a Missed Appearance for every Trigger, including a tray click. The diagnostic log records the miss. The tray still shows the next Ready state. A missed random due does not count toward the daily cap. The Pomodoro interval still completes. A Missed Appearance is not Snooze.

Keeping the surface hidden was rejected because hiding it does not release that memory. The 2026-10-21 dev sample stayed near 370 MB while hidden. Creating the surface only when a Pomodoro Trigger fires was rejected because the finish time is already known, so those 2 seconds can be spent before the interval ends. Showing a late visit, or keeping the surface for the rest of the process after one miss, was rejected because a late Character is a missed visit and one slow start would hold the memory until quit.

## Consequences

- Implemented. The 2026-11-15 unsigned sample held a hidden WebView at 335.1 MB before any visit. On 2026-11-16 the same clean VM, after this lifecycle, idle before any visit was one `aside.exe` at 12.5 MB working set and no WebView process for Aside. Show-to-first-frame time and the hidden-after-visit sample are still unmeasured.
- A surface that was only partly created is destroyed with the miss, so Idle does not keep it.
- A random deadline still ahead prepares the surface for the last 2 seconds, on the same terms as a Pomodoro. A deadline that is already past that budget is rolled forward and is not a Missed Appearance. Lengthening the budget, or starting the 2 seconds only when the visit starts, was rejected. **Make an appearance** still starts at its Trigger.
- Scout's model is about 1.1 MB. The slow planning figures in `Docs/research/Performance.md` assume a 30–150 MB model and are the wrong estimate for this budget.
- Open, not decided: the first **Make an appearance** after a gap can miss the 2-second budget, and the next one in the same run appears. Noted in [the 2026-12-16 handoff](../handoff/2026-12-16_01-15_cold-appearance-miss.md). Do not change the budget until that note is picked up.
