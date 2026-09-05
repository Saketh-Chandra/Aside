# Aside --- Naming System

## Core vocabulary

Use a small, consistent vocabulary throughout the product and codebase.

### Aside

The overall product.

Example:

> "Aside is ready."

### Appearance

One complete visible visit by a character.

Example:

> "An appearance starts."

An appearance includes entering, interacting, and leaving.

### Scene

A scripted sequence executed during an appearance.

Example:

``` text
Scene
  -> enter
  -> look
  -> speak
  -> gesture
  -> exit
```

### Encounter

A broader conceptual term for an appearance, especially for random or
game-like interactions.

Use "encounter" when the event feels spontaneous.

### Character

The 3D entity performing the appearance.

### Moment

A short user-facing interaction.

A moment may contain dialogue, animation, or an emote.

### Trigger

The event that causes an appearance.

Examples:

``` text
pomodoro.break_started
calendar.event_soon
random.encounter
system.idle
```

### Entrance / Exit

The beginning and ending choreography of an appearance.

### Nudge

A gentle productivity-oriented interaction.

Example:

> "Take a break."

## Recommended conceptual model

``` text
Trigger
   ↓
Encounter
   ↓
Appearance
   ↓
Scene
   ↓
Character
   ↓
Moment(s)
```

This is conceptual rather than a requirement that every term becomes a
code type.

## User-facing language

Prefer natural phrases:

-   "Make an appearance"
-   "Start an encounter"
-   "A character dropped by"
-   "A little aside"
-   "Show me an Aside"
-   "Dismiss"
-   "Send away"
-   "Another time"

Avoid exposing implementation terms such as:

-   renderer
-   WebView
-   IPC
-   native overlay
-   event bus
-   scene graph

unless the user is in a developer/debug context.

## Code naming

Recommended examples:

``` text
AsideApp
AppearanceManager
SceneRunner
CharacterController
TriggerManager
EventBus
CharacterManifest
SceneDefinition
OverlayWindow
```

Avoid names like:

``` text
NotificationManager
PopupManager
ElectronWindow
SpiderManManager
```

The latter names encode implementation or a specific character instead
of the product model.

## File naming

Potential examples:

``` text
scene/
character/
appearance/
trigger/
overlay/
integration/
```

A possible scene definition:

``` text
scenes/
  pomodoro-break/
  calendar-soon/
  random-wave/
  welcome/
```

A possible character package:

``` text
characters/
  test-character/
    character.glb
    metadata.json
    dialogue.json
```
