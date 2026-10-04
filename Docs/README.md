# Aside

**A lightweight desktop companion where characters briefly step into
your workday.**

Aside is a macOS + Windows desktop application built around short,
cinematic character appearances.

A Pomodoro finishes. A meeting is approaching. Something random happens.

A character appears over the desktop, enters the scene, says or does
something, and leaves.

## Concept

``` text
working
   │
   │
   ▼
┌───────────────────┐
│      Aside        │
│                   │
│       3D          │
│     character     │
│                   │
│   "Take a break." │
└───────────────────┘
   │
   ▼
working continues
```

## Stack

-   Tauri 2 + Rust --- native desktop/runtime
-   Three.js --- 3D renderer
-   TypeScript --- frontend/scene logic
-   GLB/GLTF --- character assets
-   Bun --- development/tooling
-   macOS + Windows

## Architecture

``` text
Event Source
    ↓
Event Bus
    ↓
Scene Selector
    ↓
Scene Runner
    ↓
Character Controller
    ↓
Three.js
    ↓
GLB Character
    ↓
Transparent Native Overlay
    ↓
Desktop
```

## First milestone

Build one reliable vertical slice:

``` text
tray/background
    ↓
test trigger
    ↓
transparent overlay
    ↓
Three.js
    ↓
load test GLB
    ↓
enter
    ↓
animate
    ↓
short dialogue
    ↓
exit
    ↓
hide
    ↓
stop rendering
```

Only after this works reliably should the project expand into Pomodoro,
Calendar, and other integrations.

## Documentation

-   `PROJECT_CONTEXT.md` --- full product and technical context
-   `CODING_AGENT_HANDOFF.md` --- implementation instructions for coding
    agents
-   `ARCHITECTURE_DECISIONS.md` --- architecture decisions
-   `ASIDE_BRAND_CONTEXT.md` --- meaning and philosophy behind the name
-   `ASIDE_NAMING_SYSTEM.md` --- product and code vocabulary
-   `CHARACTER_PACKAGE_FORMAT_1.md` --- version-matched Character Package
    authoring, validation, Import, and management contract
-   `CHARACTER_PACKAGE_FORMAT_0.md` --- superseded Format `0` contract
-   `THIRD_PARTY_ASSETS.md` --- licenses and attribution for bundled
    assets

## Name

**Aside**

The name comes from the storytelling/theatre concept of an "aside": a
brief moment where a character steps outside the main action to address
the audience directly.

That is exactly the product interaction we want:

> You are doing your thing.\
> A character briefly steps into the scene.\
> Something happens.\
> They leave.\
> You continue.


## Assets

Development-only Spider-Man models (do not ship):

-   `Docs/asserts/` --- development models folder
-   `Docs/asserts/License` --- CC BY 4.0 attribution
-   `Docs/asserts/spider-man_brand_new_day.glb` --- 4k resolution
-   `Docs/asserts/spider-man_brand_new_day_1k.glb` --- 1k resolution
-   `Docs/asserts/spider-man_brand_new_day_mff.glb` --- MFF resolution (multiple animations; the development Package model)