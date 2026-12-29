# Aside --- Naming System

Aside borrows its vocabulary from theatre and filmmaking: an **aside**
is a brief moment when a character steps out of the main action to
address the audience, then returns. That is the product.

Code and user-facing copy should sound like a small scene, not a
notification system.

## Language

**Aside**:
The product, and the feeling of one brief character visit.
_Avoid_: companion, companion daemon, side pet, desktop pet, overlay app

**Appearance**:
One complete visible visit: entrance, moments, exit.
_Avoid_: encounter (as a type), notification, popup, session, overlay
event

**Scene**:
The scripted sequence performed during an appearance.
_Avoid_: animation playlist, encounter script, notification template

**Capability**:
An Aside-owned requirement for an Appearance. The Package declares the Scene variants that can meet it, and Aside selects one of those variants.
_Avoid_: Action, Fallback, behavior, plugin

**Scene variant**:
An Aside-owned way of performing a Capability.
_Avoid_: Scene, Action, Clip

**Character**:
The performer in the scene that people create, import, and experience. A Character is represented on disk by exactly one Package, but is not the Package itself.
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

**Import**:
Validate a user-chosen Character Package and install an independent Aside-managed copy. A successful Import enables and selects its Character without starting an Appearance; the source folder remains untouched and unlinked.
_Avoid_: open, link, register, duplicate Reload

**Manifest**:
The Package's declaration of Character identity, assets, the Scene variants that can meet each Capability, Action-to-Clip mappings, optional static dialogue, and optional Presentation.
_Avoid_: metadata, config, character.json (as a type)

**Manifest Format**:
The integer compatibility generation of the Package contract. Manifest Format is not the Package Version.
_Avoid_: Package Version, schema version (in creator-facing language)

**Presentation**:
The Package's standing orientation of the Character in the overlay.
_Avoid_: transform, camera fix, engine orientation, up-axis (as an engine setting)

**Action**:
An Aside-normalized performance verb the Scene requests, such as idle, walk, or talk. `walk` is the travel verb played while Aside moves the Character; its Clip may be a walk, a swing, or another in-place performance. Action idle is the resting performance during an Appearance, not the Idle phase.
_Avoid_: capability, animation, clip (Clip is the asset name), Idle (the Appearance phase)

**Clip**:
The animation name inside the Character's model asset.
_Avoid_: action, track, animation (as a type)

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
Capability (Aside selects the requirement)
   ↓
Scene variant (Aside selects one the Package listed)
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

This is conceptual. Not every word needs a type. Capability and the
Scene variant are Aside-owned. Do not insert Encounter, overlay, or
renderer into this chain. Packages supply the Character and list the
variants they can perform; they do not own Scenes, Triggers, or schedules.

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
