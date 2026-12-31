# Desktop Character Companion --- Project Context

## 1. Product vision

Build a lightweight macOS + Windows desktop companion that can make a 3D
character suddenly appear over the user's desktop, deliver a short
contextual interaction, and leave.

The experience should feel closer to a small video-game encounter than a
conventional desktop notification.

Example:

1.  User is working in VS Code.
2.  A Pomodoro finishes.
3.  A transparent always-on-top character window appears near an edge of
    the screen.
4.  A GLB character enters with a game-like animation.
5.  The character notices/looks toward the user.
6.  The character speaks or displays a short message.
7.  The character performs a gesture/emote.
8.  The character exits.
9.  The overlay window hides/destroys its rendering resources.
10. The app returns to a low-overhead background/tray state.

The first character may be Spider-Man for experimentation, but the
engine must be character-agnostic. Do not hard-code Spider-Man-specific
behavior into the platform.

## 2. Core product use cases

The long-term product is event-driven.

Potential event sources:

-   Pomodoro completion / work-break transitions
-   Calendar events and upcoming meetings
-   Random ambient encounters
-   System idle/activity
-   Time of day
-   Notifications
-   User-defined reminders
-   Future integrations such as GitHub, Slack, Spotify, etc.

The event source should trigger a generic scene, not directly manipulate
Three.js.

Conceptually:

Event source -\> Event bus -\> Scene selection -\> Scene runner -\>
Character controller -\> Renderer

## 3. Technology direction

### Chosen direction

-   Desktop shell/native integration: Tauri 2 + Rust
-   3D renderer: Three.js
-   3D assets: GLB/GLTF
-   Frontend language: TypeScript
-   JS tooling/package manager/dev workflow: Bun
-   Optional settings/configuration UI: Svelte or similarly lightweight
    web UI
-   Rendering API: WebGL initially through Three.js
-   Native OS behavior: Rust/Tauri

### Explicitly NOT chosen

-   Electron
-   Raw wgpu as the initial renderer
-   Implementing GLTF parsing/skinning/animation from scratch
-   Bevy as the first implementation
-   A permanently running fullscreen WebView
-   A 24/7 high-cost 3D render loop

## 4. Why this stack

Three.js is intentionally preferred because the project needs:

-   GLB loading
-   skeletal animation
-   AnimationMixer/AnimationAction workflows
-   cameras
-   lights/materials
-   particles/effects later
-   fast iteration by a web developer
-   a large existing ecosystem and examples

The Rust/Tauri side exists to solve the things browsers cannot solve
well:

-   native transparent windows
-   always-on-top behavior
-   window positioning
-   multi-monitor awareness
-   system tray/menu bar
-   global shortcuts
-   notifications
-   application lifecycle
-   OS-specific integration
-   low-overhead background execution

Bun is primarily a developer/tooling choice. Do not make Bun a required
always-running production daemon unless there is a concrete reason. The
packaged desktop app should be Tauri/Rust + its frontend assets.

## 5. Important runtime principle

The app should be mostly dormant when no encounter is active.

Preferred lifecycle:

Background: - Rust process alive - tray/menu-bar integration alive -
event scheduler/listeners alive - no continuously rendering 3D scene -
no giant fullscreen transparent WebView

Encounter: - create/show an appropriately sized transparent native
overlay window - initialize/load Three.js scene as needed - render the
encounter - run animation/dialogue sequence - stop rendering - hide or
destroy the overlay - release temporary assets/resources when
appropriate

Do not optimize prematurely by forcing window destruction after every
encounter. Measure startup cost first. A reusable hidden overlay WebView
may be acceptable if it materially improves responsiveness and memory
remains within target. The requirement is NOT "never keep a WebView";
the requirement is "do not run an unnecessary fullscreen/high-cost
renderer 24/7."

## 6. Overlay model

The overlay is a native window, not an HTML z-index trick.

Desired properties:

-   transparent
-   frameless/decorless
-   always on top
-   excluded from normal taskbar/dock behavior where appropriate
-   non-resizable
-   positioned on a chosen monitor
-   sized around the character rather than necessarily covering the
    entire screen
-   optionally click-through when the character is not interactive
-   able to receive pointer input during interactive moments

Prefer a small native overlay window around the character:

    +------------------+
    |                  |
    |      3D          |
    |    character     |
    |                  |
    +------------------+

rather than a permanently fullscreen transparent window.

The exact transparent-window implementation is platform-sensitive.
Validate macOS and Windows independently and avoid assuming identical
behavior.

## 7. Three.js responsibilities

Three.js owns:

-   renderer
-   scene
-   camera
-   lights
-   GLB/GLTF loading
-   animation mixer
-   animation state/blending
-   character transforms
-   effects
-   local scene timing
-   rendering loop while an encounter is active

Three.js should expose a small application-level API to the scene
system, for example:

``` ts
character.enter("right")
character.play("talk")
character.say("Take a break.")
character.lookAt("user")
character.emote("point")
character.exit("right")
```

The exact API can evolve.

## 8. Scene system

Do not write trigger-specific rendering code.

A scene should be declarative/data-driven where practical.

Example conceptual scene:

``` ts
const scene = {
  character: "spiderman",
  entrance: {
    type: "walk",
    from: "right",
  },
  actions: [
    { type: "animation", name: "land" },
    { type: "say", text: "You've been working for 50 minutes." },
    { type: "animation", name: "point" },
    { type: "say", text: "Take a break." },
  ],
  exit: {
    type: "walk",
    to: "right",
  },
}
```

The scene runner should be independent from Pomodoro, Calendar, or
Random Event code.

## 9. Character packaging

Aim for a character package such as:

``` text
characters/
  spiderman/
    character.glb
    metadata.json
    portrait.png
    dialogue.json
```

The engine should be able to load different characters through metadata.

Potential metadata:

``` json
{
  "id": "spiderman",
  "displayName": "Spider-Man",
  "model": "character.glb",
  "animations": {
    "idle": "Idle",
    "talk": "Talking",
    "enter": "SwingIn",
    "exit": "SwingOut"
  }
}
```

Animation names are asset-specific. Do not assume all GLB files expose
the same animation names; normalize them through metadata.

## 10. Architecture

High-level:

``` text
                 +----------------------+
                 |       Bun            |
                 | TS / dev / tooling   |
                 +----------+-----------+
                            |
                            v
+---------------------------------------------------+
|                 Tauri 2 / Rust                    |
|                                                   |
|  Event Sources                                    |
|   - Pomodoro                                      |
|   - Calendar                                      |
|   - Random                                        |
|   - future integrations                           |
|            |                                      |
|            v                                      |
|       Event Bus                                   |
|            |                                      |
|            v                                      |
|       Scene Selector                              |
|            |                                      |
|            v                                      |
|       Scene Runner                                |
|            |                                      |
|            +--------------------+                 |
|                                 |                 |
|                      Native overlay window        |
+-------------------------+-------------------------+
                          |
                          v
                +-------------------+
                | Tauri WebView     |
                | TypeScript        |
                | Three.js          |
                |                   |
                | GLB + animations  |
                +-------------------+
```

Settings/configuration UI can be a separate Tauri window/webview.

## 11. Communication boundary

Prefer explicit commands/events between Rust and the frontend.

Rust should say things like:

-   `show_encounter`
-   `hide_encounter`
-   `set_overlay_bounds`
-   `start_scene`
-   `cancel_scene`

The frontend should report things like:

-   `scene_ready`
-   `scene_finished`
-   `scene_error`
-   `interaction_started`
-   `interaction_finished`

Avoid leaking native window details into arbitrary Three.js code.

## 12. Performance goals

The product should feel like a lightweight desktop utility.

Initial targets are intentionally approximate and should be validated by
measurement rather than treated as promises:

-   idle CPU: near-zero when no scene is active
-   idle rendering: no continuous 3D frame loop
-   no fullscreen transparent renderer unless technically necessary
-   active scene: smooth 60 FPS on a normal modern laptop where feasible
-   asset loading: avoid repeatedly downloading/re-decoding the same
    assets
-   memory: keep a bounded asset cache; do not keep every character
    resident forever
-   startup: fast enough to feel like a native utility
-   no Bun runtime required for the normal packaged app

Do not optimize based on assumptions. Add profiling/telemetry in
development builds.

## 13. Multi-monitor requirements

**Multi-monitor Stage placement (settled — see [ADR 0026](../adr/0026-multi-monitor-stage-placement.md)).**
Aside defaults to the primary Display and supports **Primary**, **Follow cursor**,
and a pinned **Specific display** (temporarily falling back to primary on
disconnect while keeping the pin saved).

Verify that Scout and the dialogue bubble fit inside the target work area
after the DPI change, including on the first Appearance. Test a negative
horizontal origin and a vertical offset.

Treat multiple displays as a first-class requirement.

The system needs to know:

-   available monitors
-   work area
-   scale factor / DPI
-   monitor containing the target point
-   primary monitor
-   orientation where relevant

Scene placement operates in **physical virtual-desktop coordinates**
(`work_area()` + `PhysicalPosition`) and sizes the overlay using the
**target** Display's `scale_factor()` rather than the source window's
`outer_size()`, because Tauri 2.11 / `tao` 0.35 converts logical positions
using the source window's scale factor.

Do not assume: - `(0,0)` is always the visible top-left of the user's
primary monitor - all monitors have the same scale - all monitors are
arranged to the right - macOS and Windows use identical coordinate
conventions

## 14. Interaction model

There should eventually be two overlay modes:

### Ambient mode

-   character is non-interactive or click-through
-   desktop apps receive normal mouse input
-   character can appear, animate, speak, and leave

### Interactive mode

-   character captures pointer input
-   user can click/tap/drag as designed
-   overlay is temporarily interactive

Do not implement click-through globally without an explicit mode.

## 15. Scene examples

### Pomodoro break

``` text
trigger: pomodoro.break_started

enter from right
land
look at user
say "You've been working for 50 minutes."
gesture "point"
say "Take a break."
exit
```

### Upcoming calendar meeting

``` text
trigger: calendar.event_soon

enter from bottom
look at user
say "You have a meeting in 10 minutes."
show event title
exit
```

### Random encounter

``` text
trigger: random.encounter

choose weighted scene
enter
perform short emote
optional one-line dialogue
exit
```

## 16. Product philosophy

The character should not feel like a notification toast.

It should feel like a tiny game character entering the user's world.

Prioritize:

1.  timing
2.  animation quality
3.  believable entrances/exits
4.  short dialogue
5.  minimal interruption
6.  performance
7.  extensibility

Avoid:

-   long messages
-   constant popups
-   intrusive behavior
-   huge overlay windows
-   always-running rendering
-   coupling every integration to the renderer

## 17. Legal/IP note

The engine must be generic. If Spider-Man or another copyrighted
character is used in a public/commercial product, verify
licensing/permission. Development can use placeholder/test assets, but
the architecture should not depend on one proprietary character.

## 18. Reference project

The original inspiration is the Electron Spider-Man hydration project:

https://github.com/thekripaverse/spider-man-hydration/tree/main

Use it as behavioral inspiration for: - transparent desktop overlay -
always-on-top character - tray/background utility

Do not copy its Electron architecture into this project.

## 19. Current implementation priority

Build the smallest vertical slice first:

1.  Tauri app launches on macOS and Windows.
2.  Tray/background lifecycle works.
3.  Native transparent overlay window can be shown/hidden.
4.  Overlay can be positioned and sized.
5.  Three.js renders one test GLB.
6.  One skeletal animation plays.
7.  A simple enter -\> talk -\> exit scene works.
8.  Scene finishes and renderer stops.
9.  Overlay disappears.
10. Measure idle and active CPU/RAM.
11. Only then build Pomodoro/Calendar/Random event sources.

Do not build the full event ecosystem before the core encounter loop
works.
