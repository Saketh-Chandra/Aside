# Aside

A desktop app where a 3D Character steps onto your screen to remind you to drink water, stand up, and walk away from your desk. Then it leaves. This glossary defines the domain language for daily utility and the Appearance lifecycle.

## Appearances

**Appearance**:
One complete visible visit: entrance, moments, exit.
_Avoid_: encounter (as a type), notification, popup, session, overlay event

**Idle**:
The Appearance phase when no visit is in progress.
_Avoid_: Action idle, Ready

**Scene**:
The scripted sequence performed during an Appearance.
_Avoid_: animation playlist, encounter script, notification template

**Capability**:
An Aside-owned requirement for an Appearance. The Package declares the Scene variants that can meet it, and Aside selects one of those variants.
_Avoid_: Action, Fallback, behavior, plugin

**Scene variant**:
An Aside-owned way of performing a Capability.
_Avoid_: Scene, Action, Clip

**Character**:
The performer in the Scene that people create, import, and experience. A Character is represented on disk by exactly one Package, but is not the Package itself.
_Avoid_: avatar, NPC, mascot, pet, model (in user-facing copy), Package

**Built-in Character**:
The Aside-owned Character that always ships, stays enabled, and becomes Selected when the previous selection is unavailable.
_Avoid_: Fox (as the type), default Character, fallback Package, mascot

**Selected Character**:
The one enabled Character that performs every Appearance. Other enabled Characters are available for selection; the Built-in Character is selected whenever the previous selection becomes unavailable.
_Avoid_: active Package, default Character, random cast

**Package**:
A versioned, portable on-disk folder that represents exactly one Character: Manifest plus assets. Use Character Package in technical authoring, import validation, and diagnostics; ordinary product language may simply say Character.
_Avoid_: plugin, bundle, mod, skin, pack (as a multi-character unit)

**Package Version**:
The semantic version of one Character Package release. It identifies changes to that Character's content and is distinct from Manifest Format.
_Avoid_: Manifest Format, app version

**Package ID**:
The unique identity of one Package, separate from the name people see. Two Characters may share words in their names when their Package IDs differ. A reserved Package ID cannot be taken.
_Avoid_: display name, Character name, generic name

**Import**:
Validate a user-chosen Character Package and install an independent Aside-managed copy. A successful Import enables and selects its Character without starting an Appearance; the source folder remains untouched and unlinked.
_Avoid_: open, link, register, duplicate Reload

**Manifest**:
The Package's declaration of Character identity, assets, the Scene variants that can meet each Capability, Action-to-Clip mappings, optional Dialogue, and optional Presentation.
_Avoid_: metadata, config, character.json (as a type)

**Dialogue**:
The Character's own sentences for a Trigger. Each Trigger key holds one or more lines. When Dialogue for the Trigger that started the Appearance has a line, Aside chooses one of those lines. A matching Tag replaces that key's general lines for the visit.
_Avoid_: catalog, script, subtitle, chat

**Line catalog**:
Aside-owned sentences shipped with the app. Each sentence is tagged for a Trigger and may carry a Tag. A visit uses the Line catalog only when that Character's Dialogue has no line for the Trigger. Sentences someone adds join the same catalog.
_Avoid_: database, semantic search, Dialogue, chat

**Tag**:
A fact Aside already records that narrows the lines of one Trigger. The most specific matching Tag replaces that Trigger's general lines for the visit.
_Avoid_: keyword, Trigger, Dialogue key

**Manifest Format**:
The integer compatibility generation of the Package contract. Manifest Format is not the Package Version.
_Avoid_: Package Version, schema version (in creator-facing language)

**Presentation**:
The Package's standing orientation of the Character in the overlay.
_Avoid_: transform, camera fix, engine orientation, up-axis (as an engine setting)

**Action**:
An Aside-normalized performance verb the Scene requests, such as idle, walk, or talk. `walk` is the travel verb played while Aside moves the Character; its Clip may be a walk, a swing, or another in-place performance. The idle Action is the rest performance at the rest spot before the line, not the Idle phase.
_Avoid_: capability, animation, clip (Clip is the asset name), Idle (the Appearance phase)

**Clip**:
The animation name inside the Character's model asset.
_Avoid_: action, track, animation (as a type)

**Play**:
One complete pass of a Clip, from its first frame through its last frame.
_Avoid_: loop, second, timer

**Fallback**:
Playing the idle Clip when the selected Scene variant requests an Action whose mapped Clip is absent. A missing idle Clip fails the Appearance.
_Avoid_: capability fallback, degrade, substitute

**Disable**:
Keep an imported Package installed and listed while making its Character ineligible for future Appearances. An active Appearance may finish; if the disabled Character was selected, the Built-in Character becomes selected.
_Avoid_: Pause, Snooze, Remove, delete

**Remove**:
Delete an imported Package from Aside while leaving the folder it was imported from untouched. Removing a selected Character selects the Built-in Character instead.
_Avoid_: Disable, uninstall source files

**Reload**:
Replace an imported Package from a user-chosen folder with the same Package ID. Aside replaces its installed copy only after the replacement passes validation; failure preserves the installed Package.
_Avoid_: duplicate Import, refresh, retained source link

**Trigger**:
The cue that may start an Appearance, such as a Pomodoro completion or a tray test.
_Avoid_: notification event, overlay event, renderer event

**Missed Appearance**:
A Trigger that produced no visible visit because the Character was not on the Stage in time. The Trigger still occurred.
_Avoid_: Snooze, failed Appearance, skipped visit

**Pending Completion**:
At most one expiring Pomodoro completion Trigger waiting to become an Appearance.
_Avoid_: queue, backlog, notification history

**Visit outcome**:
What became of one Trigger: Presented (the Character reached the Stage), Missed (a Missed Appearance), Dropped (Snooze was on), Merged (it came due again while a held visit was waiting), Silenced (a take-a-break Reminder during Pomodoro Work), or Replaced (it came due with a Reminder that took its place).
_Avoid_: status, result, failed, skipped (as a catch-all)

**Recent visits**:
The person's record of the last seven days of Triggers and their Visit outcomes, kept on this computer.
_Avoid_: history log, analytics, diagnostic log

**Stage**:
The desktop edge or corner an Appearance occupies.
_Avoid_: dock, window position, screen side, overlay placement

**Display**:
A connected screen surface that can host the Stage. Aside targets the primary Display, the Display under the pointer, or a pinned Display (temporarily falling back to the primary Display while disconnected).
_Avoid_: monitor, screen, output, secondary monitor

## Pomodoro

**Pomodoro**:
Aside-owned two-phase timer that alternates Work and Break. Completing a phase emits a Trigger; the next phase waits for an explicit Start.
_Avoid_: session, focus timer, frontend timer

**Work**:
The focused interval of a Pomodoro cycle.
_Avoid_: session, pomodoro (as a phase name)

**Long Work**:
A finished Work interval of at least 50 minutes. Long Work is a Tag on the Work-completion Trigger.
_Avoid_: time at the desk, a Dialogue key

**Break**:
The rest interval that follows a completed Work.
_Avoid_: pause, snooze, long break

**Ready**:
The timer is waiting for an explicit Start of the current Work or Break interval.
_Avoid_: idle (Idle is an Appearance phase), completed (completion is a transition, not a status)

**Pause**:
Freeze remaining duration of the active Pomodoro interval. Pause does not suppress Appearances.
_Avoid_: snooze, pause appearances, stop

**Snooze**:
Suppress Appearances until a timestamp. Completions and Reminders still come due; their visits are dropped.
_Avoid_: pause, mute, do not disturb

**Reset**:
Abandon the current cycle and return to Ready Work. Reset emits no Trigger.
_Avoid_: cancel (Cancel is for Appearances), stop, skip (as a separate command)

## Schedules

**Schedule**:
An Aside-owned rule that fires a Trigger on its own, by the clock, by the person's activity, or at random. Pomodoro and the tray are not Schedules; the person starts those.
_Avoid_: Trigger source (Pomodoro and the tray are sources too), timer, cron

**Reminder**:
A Schedule whose due visit waits while the person is Away, instead of being skipped. Repeats that come due while waiting merge into one visit. Snooze still drops it.
_Avoid_: notification, alarm, Random schedule

**Personal reminder**:
A Reminder the person writes: their own short text at a local date and time, once or repeating. The Character speaks a framing line first, then shows the text exactly; it does not reword it.
_Avoid_: custom reminder, alarm, event, task, note

**Away**:
The person has given the computer no keyboard or mouse input for a set number of minutes. Being Away that long also counts as a break.
_Avoid_: idle (Idle is an Appearance phase), offline, inactive

**Random schedule**:
The bounded ambient Schedule that may present Appearances during Active hours without a Pomodoro cue. A due random visit that cannot be presented is skipped, not held.
_Avoid_: reminder, notification interval, desktop pet loop

**Active hours**:
The same-day local window when a random Appearance may be presented.
_Avoid_: work hours, focus time, calendar availability

**Daily cap**:
The maximum number of presented random Appearances in one local calendar day. Skipped dues do not count.
_Avoid_: quota, rate limit, notification budget

**Cooldown**:
Silence after the user sends away a random Appearance. Cooldown is not Snooze and does not apply to Pomodoro visits.
_Avoid_: pause, snooze, debounce
