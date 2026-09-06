# Aside

A desktop companion that lets a character make a brief Appearance during the workday, then leave. This glossary is the domain language for daily utility and the Appearance lifecycle.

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

**Character**:
The performer in the Scene.
_Avoid_: avatar, NPC, mascot, pet, model (in user-facing copy)

**Package**:
A versioned on-disk folder that supplies exactly one Character: Manifest plus assets.
_Avoid_: plugin, bundle, mod, skin, pack (as a multi-character unit)

**Manifest**:
The Package's declaration of Character identity, assets, Action-to-Clip mappings, optional static dialogue, and optional Presentation.
_Avoid_: metadata, config, character.json (as a type)

**Presentation**:
The Package's standing orientation of the Character in the overlay.
_Avoid_: transform, camera fix, engine orientation, up-axis (as an engine setting)

**Action**:
An Aside-normalized performance verb the Scene requests, such as idle, walk, or talk. Action idle is the resting performance during an Appearance, not the Idle phase.
_Avoid_: capability, animation, clip (Clip is the asset name), Idle (the Appearance phase)

**Clip**:
The animation name inside the Character's model asset.
_Avoid_: action, track, animation (as a type)

**Fallback**:
Playing the idle Clip when another Action's mapped Clip is absent from the model. If the idle Clip is also absent, the Appearance fails.
_Avoid_: capability fallback, degrade, substitute

**Trigger**:
The cue that may start an Appearance, such as a Pomodoro completion or a tray test.
_Avoid_: notification event, overlay event, renderer event

**Pending Completion**:
At most one expiring Pomodoro completion Trigger waiting to become an Appearance.
_Avoid_: queue, backlog, notification history

**Stage**:
The desktop edge or corner an Appearance occupies.
_Avoid_: dock, window position, screen side, overlay placement

## Pomodoro

**Pomodoro**:
Aside-owned two-phase timer that alternates Work and Break. Completing a phase emits a Trigger; the next phase waits for an explicit Start.
_Avoid_: session, focus timer, frontend timer

**Work**:
The focused interval of a Pomodoro cycle.
_Avoid_: session, pomodoro (as a phase name)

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
Suppress Appearances until a timestamp. Completions still occur; their visits are dropped.
_Avoid_: pause, mute, do not disturb

**Reset**:
Abandon the current cycle and return to Ready Work. Reset emits no Trigger.
_Avoid_: cancel (Cancel is for Appearances), stop, skip (as a separate command)

## Random schedule

**Random schedule**:
A bounded ambient Trigger source that may present Appearances during Active hours without a Pomodoro cue.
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
