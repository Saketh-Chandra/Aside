# Coding Agent Handoff --- Desktop Character Companion

## Mission

Implement a macOS + Windows desktop companion with a lightweight
background/tray process and an on-demand transparent 3D character
overlay.

The character should appear like a small game encounter:

-   enter the desktop
-   animate
-   optionally speak/display a short message
-   gesture
-   leave
-   disappear

The first milestone is a single end-to-end encounter using a test GLB
asset.

## Non-negotiable architectural decisions

1.  Use Tauri 2 + Rust for native desktop behavior.
2.  Use Three.js + TypeScript for 3D rendering.
3.  Use Bun for JS/TS development, package management, scripts, and
    tooling.
4.  Use GLB/GLTF character assets.
5.  Do NOT use Electron.
6.  Do NOT implement a custom GLTF/skinning/animation renderer.
7.  Do NOT use raw wgpu as the first 3D layer.
8.  Do NOT create a permanently fullscreen 3D WebView.
9.  The application must be event-driven and mostly dormant when no
    encounter is active.
10. Keep the rendering layer independent from event integrations.

## First deliverable

Create a minimal vertical slice:

``` text
launch
  -> tray/background app
  -> trigger test encounter
  -> show transparent overlay
  -> load GLB
  -> play animation
  -> run enter/talk/exit sequence
  -> stop render loop
  -> hide overlay
  -> return to idle
```

A developer should be able to run one command during development and see
the character appear.

## Suggested repository structure

Adapt to the generated Tauri project rather than forcing this exact
layout:

``` text
/
├── package.json
├── bun.lock
├── README.md
├── src/
│   ├── main.ts
│   ├── renderer/
│   │   ├── App.ts
│   │   ├── renderer.ts
│   │   ├── scene/
│   │   │   ├── SceneRunner.ts
│   │   │   ├── SceneTypes.ts
│   │   │   └── scenes/
│   │   ├── character/
│   │   │   ├── Character.ts
│   │   │   ├── CharacterController.ts
│   │   │   └── CharacterManifest.ts
│   │   └── assets/
│   └── settings/
├── public/
│   └── characters/
│       └── test-character/
│           ├── character.glb
│           └── metadata.json
└── src-tauri/
    ├── src/
    │   ├── main.rs
    │   ├── lib.rs
    │   ├── commands.rs
    │   ├── events.rs
    │   ├── overlay.rs
    │   └── state.rs
    ├── capabilities/
    └── tauri.conf.json
```

The exact structure is flexible. Keep modules small and responsibilities
obvious.

## Native overlay requirements

The overlay should be:

-   transparent
-   frameless
-   always on top
-   non-resizable
-   positionable
-   small enough to bound the character
-   hidden when not in use

Prefer a small overlay window over a fullscreen transparent window.

The window should support:

-   show
-   hide
-   move
-   resize
-   set always-on-top
-   detect monitor/scale
-   eventually toggle click-through

Do not assume a single-platform implementation. macOS and Windows must
both be tested.

## Three.js requirements

Use standard Three.js APIs.

Expected components:

``` text
THREE.Scene
THREE.WebGLRenderer
THREE.PerspectiveCamera
THREE.AnimationMixer
GLTFLoader
```

Potential later additions:

``` text
OrbitControls (debug only)
DRACOLoader
KTX2Loader
EffectComposer
```

Do not add heavy dependencies unless needed.

The renderer should have a clear lifecycle:

``` ts
start()
loadCharacter()
playScene()
stop()
dispose()
```

When stopped, cancel `requestAnimationFrame` and release renderer/scene
resources as appropriate.

## Character abstraction

Do not expose raw Three.js objects to the scene/event system.

Prefer something conceptually like:

``` ts
interface CharacterController {
  load(): Promise<void>
  play(animation: string): Promise<void>
  stop(animation?: string): void
  say(text: string): Promise<void>
  enter(direction: Direction): Promise<void>
  exit(direction: Direction): Promise<void>
  lookAt(target: Target): Promise<void>
  emote(name: string): Promise<void>
  dispose(): void
}
```

The exact API is up to the implementation.

## Scene runner

The SceneRunner should execute ordered actions.

Conceptual example:

``` ts
await runner.run({
  character: "test-character",
  actions: [
    { type: "enter", direction: "right" },
    { type: "animation", name: "idle" },
    { type: "say", text: "Hello." },
    { type: "emote", name: "wave" },
    { type: "exit", direction: "right" }
  ]
})
```

Scene actions should be cancellable.

If the app is shutting down or the user dismisses an encounter:

``` text
cancel scene
-> stop animation
-> hide overlay
-> dispose/release scene resources
```

## Events

Use a generic event model.

Examples:

``` ts
type AppEvent =
  | { type: "pomodoro.break_started" }
  | { type: "calendar.event_soon"; eventId: string }
  | { type: "random.encounter" }
  | { type: "system.idle"; durationSeconds: number }
  | { type: "test.trigger" };
```

Do not implement Calendar integration in milestone 1.

Use `test.trigger` first.

## Rust/frontend boundary

Keep native functionality in Rust.

Rust owns:

-   application lifecycle
-   tray
-   overlay window
-   monitor information
-   OS integrations
-   event sources
-   scheduling
-   persistence later

Frontend owns:

-   Three.js
-   GLB loading
-   animation
-   scene presentation
-   character behavior
-   dialogue presentation

Use explicit Tauri commands/events.

Avoid a large generic IPC abstraction before there are real
requirements.

## Development UX

Use Bun.

Suggested scripts:

``` json
{
  "scripts": {
    "dev": "tauri dev",
    "build": "tauri build",
    "check": "tsc --noEmit",
    "test": "bun test",
    "format": "..."
  }
}
```

The exact commands may differ depending on the Tauri scaffold and chosen
formatter.

Do not introduce npm/pnpm/yarn unless a dependency specifically requires
it.

## Asset strategy

For development, use a legally usable test GLB.

Do not require Spider-Man assets to be present for the repository to
build.

A missing character asset should produce a clear development error, not
crash the entire application.

Character metadata should map normalized actions to actual GLB animation
clip names.

Example:

``` json
{
  "id": "test-character",
  "model": "character.glb",
  "animations": {
    "idle": "Idle",
    "talk": "Talk",
    "wave": "Wave"
  }
}
```

## Performance requirements

Important:

The background process should not continuously run a Three.js render
loop.

When no encounter is active:

``` text
requestAnimationFrame -> STOPPED
renderer -> inactive
overlay -> hidden
```

During an encounter:

``` text
requestAnimationFrame -> ACTIVE
```

After the encounter:

``` text
requestAnimationFrame -> STOPPED
```

Measure:

-   idle RAM
-   idle CPU
-   active RAM
-   active CPU
-   time to show overlay
-   time to first rendered frame
-   time to load GLB

Do not invent performance numbers in documentation until measured on
both macOS and Windows.

## Window lifecycle strategy

Start simple:

``` text
create overlay
show
render scene
hide
```

Do not immediately implement complicated pooling or process teardown.

After the vertical slice works, benchmark:

A. Keep hidden WebView/renderer alive between encounters.

B. Destroy/recreate renderer/webview between encounters.

Choose based on actual:

-   memory
-   startup latency
-   visual smoothness
-   platform stability

The requirement is performance, not dogmatic destruction/recreation.

## Multi-monitor

Before implementing placement logic, inspect Tauri's monitor/window
APIs.

The scene placement API should eventually accept something like:

``` ts
type SpawnLocation =
  | { type: "screen-edge"; edge: "left" | "right" | "top" | "bottom" }
  | { type: "monitor"; monitorId: string; anchor: "center" | "corner" }
  | { type: "point"; x: number; y: number };
```

Convert logical placement to the correct native window bounds.

Test at least:

-   one monitor
-   two monitors
-   different scaling factors
-   primary monitor on either side
-   macOS Retina
-   Windows display scaling

## Interaction/click-through

Do not make the entire overlay permanently capture input.

Eventually support:

``` text
ambient:
  click-through

interactive:
  accepts input
```

For milestone 1, normal interaction is acceptable. Add click-through
only after the basic scene works.

## Error handling

A failed encounter must not kill the tray/background application.

Examples:

-   GLB failed to load
-   animation name missing
-   renderer initialization failure
-   monitor lookup failure
-   overlay window creation failure

Preferred behavior:

``` text
log error
cancel encounter
hide overlay
return to idle
```

## Testing priorities

### Unit tests

-   scene action sequencing
-   scene cancellation
-   character manifest parsing
-   event routing
-   weighted random scene selection later

### Manual tests

-   transparent overlay
-   always-on-top
-   move overlay
-   show/hide
-   GLB load
-   animation
-   scene completion
-   repeated encounters
-   macOS
-   Windows

## Development phases

### Phase 0 --- Scaffold

-   Tauri 2
-   Bun
-   TypeScript
-   Three.js
-   Rust
-   basic tray/background app

### Phase 1 --- Overlay

-   transparent native window
-   always-on-top
-   positioning
-   show/hide
-   macOS + Windows verification

### Phase 2 --- Three.js

-   WebGL renderer
-   camera
-   basic light
-   GLB loader
-   test character
-   one animation

### Phase 3 --- Encounter

-   SceneRunner
-   enter
-   idle
-   dialogue
-   gesture
-   exit
-   cancellation
-   cleanup

### Phase 4 --- Event system

-   event bus
-   test event
-   Pomodoro event

### Phase 5 --- Product integrations

-   Calendar
-   notifications
-   random encounters
-   preferences

### Phase 6 --- Polish

-   animation blending
-   camera behaviors
-   better spawn/exit choreography
-   effects
-   asset caching
-   memory profiling
-   accessibility/preferences
-   packaging/signing

## What NOT to do during initial implementation

Do not:

-   build Calendar integration first
-   build an AI dialogue system first
-   build a database first
-   build authentication
-   build a plugin ecosystem
-   implement raw wgpu
-   implement custom GLTF loading
-   build a fullscreen renderer
-   create a complicated ECS/game engine
-   optimize without measurements
-   hard-code Spider-Man-specific logic into the core

## Definition of done for first milestone

A developer can run:

``` bash
bun install
bun run dev
```

Then trigger a development test event and observe:

1.  app stays in background/tray
2.  transparent overlay appears
3.  test GLB loads
4.  character enters
5.  animation plays
6.  character displays/says a short test message
7.  character exits
8.  overlay disappears
9.  rendering stops
10. app remains alive and ready for another encounter

Repeat the encounter several times without restarting the app.

The first milestone is successful only when the loop is reliable on both
macOS and Windows.

## Agent working style

Before making major architectural changes:

1.  Inspect the existing repository.
2.  Check the current Tauri version and generated structure.
3.  Prefer current official Tauri APIs.
4.  Keep the first implementation small.
5.  Run TypeScript checks and Rust checks frequently.
6.  Test on both target OSes when possible.
7.  Record platform-specific discoveries in `docs/platform-notes.md`.
8.  Do not introduce a new abstraction unless the current milestone
    needs it.
9.  Keep commits logically separated if working in Git.
10. Update this handoff when an architectural decision changes.

## Reference documentation

Official Tauri documentation: https://v2.tauri.app/

Three.js: https://threejs.org/

Bun: https://bun.com/

Original inspiration:
https://github.com/thekripaverse/spider-man-hydration/tree/main
