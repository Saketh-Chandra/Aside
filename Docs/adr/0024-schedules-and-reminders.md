---
status: accepted
date: 2026-12-19
---

# Schedules and Reminders: water and take-a-break first

Aside's bet is that a Character walking onto the screen gets attention a notification does not. Pomodoro and random visits are too few to test that. Aside adds two Reminders, water and take-a-break, on a shared base called a Schedule. People then use it for a week or two. The [Scene Studio](0021-scene-studio.md) waits on what they learn.

A Schedule is an Aside-owned rule that fires a Trigger on its own: by the clock, by the person's activity, or at random. Pomodoro and the tray are not Schedules, because the person starts those. Each Schedule says what happens to a due visit that cannot be presented. A Reminder holds it. The Random schedule skips it, as [ADR 0010](0010-bounded-random-skip-reschedule.md) already says. The base is designed so the Random schedule fits. The Random schedule moves onto it only after water and take-a-break work, and keeps its current code until then.

Aside reads how long since the last keyboard or mouse input: `GetLastInputInfo` on Windows, `CGEventSourceSecondsSinceLastEventType` on macOS. It reads only that elapsed time, never keys or positions, and it does not store it. The person is Away after 5 minutes without input. That number is adjustable.

A Reminder that comes due while the person is Away holds one visit until they are back. Repeats that come due while it is held merge into that one visit, and its clock restarts from the visit. Snooze drops Reminder visits with no catch-up visit when Snooze ends, the same as Pomodoro completions. Reminders have no Active hours. A Reminder only plays when the person is at the computer, so an evening of work still gets water.

Water comes every 60 minutes. It comes during Pomodoro Work too. Take-a-break comes after 50 active minutes without an Away gap. Being Away for 5 minutes counts as a break and restarts the count. Take-a-break is silent during Pomodoro Work, because Pomodoro's own end-of-Work visit already asks for a break. Its count restarts after a Pomodoro Break. When water and take-a-break come due together, one visit plays, take-a-break wins, and water's clock restarts. Both are on by default after install. Every number is adjustable in Settings.

Manifest Format 4 adds Dialogue keys for water and take-a-break. A visit uses the Character's own lines when it has them. Otherwise it uses the Line catalog: Aside's default sentences for that Trigger plus any the person added, as for every other Trigger. Format 1, 2, and 3 stay valid and use the catalog for these two Triggers.

Every Trigger, not only Reminders, gets a Visit outcome: Presented, Missed, Dropped, Merged, Silenced, or Replaced. Settings gains a **Reminders** page and a **Recent visits** page. Recent visits shows seven days of outcomes and their reasons, kept on this computer. Under [ADR 0023](0023-public-aside-command.md), `aside` can read Recent visits and change Reminder settings. It cannot fire a water or take-a-break visit.

## Rejected

- One general reminder where the person types the text, with water and take-a-break as presets. The Character would read out a note instead of speaking as itself, which changes the experiment. Custom reminders come next on this base, with the person's text framed by the Character.
- Water and take-a-break as lines inside the Random schedule. A random visit is skipped during Work, after the Daily cap, and in Cooldown, so a person could not rely on it.
- Two separate features with no shared base. Custom reminders would rebuild the same rules.
- Moving the Random schedule onto the base now. It would rewrite a working scheduler during the test, and the Random schedule is tied to surface preparation in [ADR 0019](0019-release-appearance-surface-at-idle.md).
- Take-a-break on a plain clock. It would fire right after the person came back from a walk.
- Separate thresholds for Away and for a break. The two numbers mean nearly the same thing.
- Holding every due visit while Away and playing them in a row. The person would come back to a burst.
- Holding Reminders through Snooze. Snooze is the person asking for quiet, and a burst afterwards punishes that.
- Two visits, or one visit with both lines, when water and take-a-break come due together. Visits stay rare, and a visit has one line.
- Active hours for Reminders. Away detection already covers "not at the computer."
- Off by default. Testers rarely open Settings, so the test would learn nothing.
- A tray count of dropped visits, or the diagnostic log only. Neither shows the reason for each outcome.

## Consequences

- Watching a video or sitting in a meeting without typing counts as Away. A long video counts as a break.
- The macOS call is expected to need no permission prompt. A real Mac has to confirm that before the Mac build ships. If it needs one, the Mac runs both Reminders on the clock only.
- A visit held while Away plays shortly after the person returns. Its surface cannot be prepared ahead, so it starts cold within the 2-second budget, the open cold-start case noted in [ADR 0019](0019-release-appearance-surface-at-idle.md).
- Recent visits is new local data. The [README privacy note](../../README.md#privacy-and-local-data) names it, along with the input-time read.
- `random-state.json` and the Random schedule's tests are untouched by this slice.
- Custom reminders, the Random schedule's move onto the base, and a Trigger for "an app asked for a visit" are later decisions.
