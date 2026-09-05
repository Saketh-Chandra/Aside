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

**Moment**:
A short beat inside a scene: a look, a line, a gesture.
_Avoid_: step, action item, alert

**Entrance / Exit**:
The blocking that begins and ends an appearance.
_Avoid_: show/hide window, spawn/despawn, open/close overlay

**Trigger**:
The cue that starts an appearance (a Pomodoro ending, a test tray
command). In filmmaking terms this is a cue; in code keep **Trigger**.
_Avoid_: notification event, overlay event, renderer event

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
Character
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
Encounter, overlay, or renderer into this chain.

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
Trigger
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
