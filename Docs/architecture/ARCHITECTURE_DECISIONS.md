# Architecture Decision Log

## ADR-001 --- Tauri instead of Electron

Status: Accepted

### Decision

Use Tauri 2 + Rust as the desktop shell.

### Reason

The product is a lightweight background utility with occasional
rendering. Electron's bundled Chromium runtime is unnecessary overhead
for this use case.

### Consequence

Native behavior belongs in Rust/Tauri; the frontend remains a
TypeScript/WebView layer.

------------------------------------------------------------------------

## ADR-002 --- Three.js instead of raw wgpu

Status: Accepted

### Decision

Use Three.js for the 3D character renderer.

### Reason

The product needs GLB/GLTF loading, skeletal animation, cameras,
materials, lighting, and rapid iteration. Three.js provides these
capabilities without requiring the team to implement a
rendering/asset/animation stack.

### Consequence

Do not build a custom GLTF/skinning system unless a future, measured
requirement makes it necessary.

------------------------------------------------------------------------

## ADR-003 --- Bun as development tooling

Status: Accepted

### Decision

Use Bun for package management, TypeScript tooling, scripts, and
development workflow.

### Reason

The team wants fast iteration and a simple JS/TS toolchain.

### Consequence

Bun is not a mandatory production background runtime. The packaged
desktop application should primarily be the Tauri/Rust application plus
frontend assets.

------------------------------------------------------------------------

## ADR-004 --- Event-driven encounter engine

Status: Accepted

### Decision

Integrations produce events; events select scenes; scenes control
characters.

### Reason

Pomodoro, Calendar, Random, and future integrations should not know
anything about Three.js implementation details.

### Consequence

Use:

Event -\> Scene selection -\> Scene runner -\> Character controller -\>
Renderer

------------------------------------------------------------------------

## ADR-005 --- On-demand rendering

Status: Accepted

### Decision

Do not continuously render a 3D scene when no encounter is active.

### Reason

The application is primarily a background utility. Rendering should
happen only while a character encounter is visible.

### Consequence

The renderer needs explicit start/stop lifecycle management.

------------------------------------------------------------------------

## ADR-006 --- Small overlay window

Status: Accepted

### Decision

Prefer a small transparent native overlay around the character instead
of a fullscreen transparent window.

### Reason

Smaller windows reduce unnecessary surface area and make the native
overlay model more appropriate for the product.

### Consequence

Placement and animation may involve moving/resizing the native overlay.

------------------------------------------------------------------------

## ADR-007 --- Character-agnostic assets

Status: Accepted

### Decision

Treat characters as data/assets described by manifests.

### Reason

The platform should support many characters and scenes.

### Consequence

Spider-Man is a development/example character, not the engine
architecture.

------------------------------------------------------------------------

## Open decisions

### O-001 --- Keep WebView alive vs recreate

Needs measurement.

Compare:

A. hidden reusable renderer/WebView B. destroy/recreate after encounters

Measure memory and first-frame latency on macOS and Windows.

### O-002 --- Renderer window size strategy

Needs prototype.

Options:

A. fixed character-sized overlay B. dynamically resized to model bounds
C. larger scene window for cinematic movement

Start with A.

### O-003 --- Dialogue presentation

Needs product decision.

Possible options:

-   speech bubble rendered in Three.js
-   HTML overlay inside the same WebView
-   native window text
-   audio + subtitle

Start with a simple HTML/Three.js test label, then revisit.

### O-004 --- Audio

Not required for first milestone.

Future requirements may include: - character voice - sound effects -
spatial-ish presentation - mute/volume settings

### O-005 --- Asset compression

Investigate later: - Draco - Meshopt - KTX2/Basis textures

Only after the first uncompressed GLB pipeline works.
