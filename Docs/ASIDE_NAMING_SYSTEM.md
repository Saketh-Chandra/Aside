# Aside --- Naming System

Aside borrows its vocabulary from theatre and filmmaking: an **aside**
is a brief moment when a character steps out of the main action to
address the audience, then returns. That is the product.

Code and user-facing copy should sound like a small scene, not a
notification system.

## Language

**Aside**:
The product, and the feeling of one brief character visit.
_Avoid_: app, overlay app, companion daemon

**Appearance**:
One complete visible visit: entrance, moments, exit.
_Avoid_: encounter (as a type), notification, popup, session, overlay
event

**Scene**:
The scripted sequence performed during an appearance.
_Avoid_: animation playlist, encounter script, notification template

**Character**:
The performer in the scene.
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

**Idle**:
The Appearance phase when no visit is in progress.
_Avoid_: Action idle, Ready

**Moment**:
A short beat inside a scene: a look, a line, a gesture.
_Avoid_: step, action item, alert

**Entrance / Exit**:
The blocking that begins and ends an appearance.
_Avoid_: show/hide window, spawn/despawn, open/close overlay

**Stage**:
The edge or corner of the work area an Appearance occupies. Entrance and exit face that same side.
_Avoid_: dock, window position, screen side, overlay placement

**Trigger**:
The cue that starts an appearance (a Pomodoro ending, a test tray
command). In filmmaking terms this is a cue; in code keep **Trigger**.
_Avoid_: notification event, overlay event, renderer event

**Pause**:
Freeze remaining Pomodoro time. Does not suppress appearances.
_Avoid_: snooze, pause appearances

**Snooze**:
Suppress appearances until a time. Timer completions still happen.
_Avoid_: pause, mute, reminder snooze

**Ready**:
The Pomodoro is waiting for an explicit Start of Work or Break.
_Avoid_: Idle (Appearance phase), Action idle, completed (as a timer status)

**Encounter**:
Audience flavor for an appearance that feels spontaneous. Not a
lifecycle type and not a code type. **Appearance** is canonical.
_Avoid_: using Encounter in Rust/TS type names or IPC

**Nudge**:
A gentle, productivity-oriented moment (“Take a break.”).
_Avoid_: reminder, alert, notification

**Visit**:
Casual synonym for an appearance in copy. Not a code type.

## Runtime chain

``` text
Trigger (cue)
   ↓
Scene
   ↓
Appearance
   ↓
Character (from Package)
   ↓
Moment(s)
```

``` text
Appearance
  -> entrance
  -> moments (look, speak, gesture)
  -> exit
```

This is conceptual. Not every word needs a type. Do not insert
Encounter, overlay, renderer, or Capability into this chain. Packages
supply the Character; they do not own Scenes, Triggers, or schedules.

## Audience language

Prefer:

-   "Make an appearance"
-   "A little aside"
-   "A character dropped by"
-   "Send away" / "Send them on their way"
-   "Another time"

Avoid exposing:

-   renderer, WebView, IPC, native overlay, event bus, scene graph
-   start/stop session, dismiss notification, trigger overlay

## Code naming

Use the glossary in types and modules:

``` text
AppearanceSession
AppearanceRenderer
SceneRunner
CharacterController
CharacterManifest
Package
Trigger
Stage
Action
Clip
Presentation
```

Keep native window details behind names like `OverlayWindow` in Rust.
Do not name types `NotificationManager`, `PopupManager`,
`EncounterRenderer`, or after a specific character.

## Folders

``` text
appearance/
scene/
character/
trigger/
overlay/
```

On-disk Packages live under a characters folder (one Character per
Package), not inside those source modules.
