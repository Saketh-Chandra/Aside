---
status: accepted
date: 2026-09-07
---

# Package owns standing Presentation

The overlay is Y-up with feet down. Fox already matches that, so an engine-wide axis guess would be guessing at the wrong Character. When a Package’s GLB stands upside down (Sketchfab FBX Z-up, leftover web/skill meshes), the Manifest declares Presentation — today `rotateZDeg: 180` on Spider-Man. The engine applies that number; it does not infer up-axis from the file.

Rejected: rotating every Character; auto-detecting Sketchfab nodes; treating upside-down as an Appearance or camera bug.

## Consequences

- Fox omits Presentation and stays unchanged.
- Extra weapon/web/skill meshes are Package geometry. Hide them as props; do not change the engine camera to crop them.
- Swing choreography is still out of scope. Presentation is standing orientation only.
- 2026-09-07: Spider-Man still stands wrong after `rotateZDeg: 180`. Accepted leftover on the debug-only Package. Do not reopen as an engine or camera bug. A later Manifest tweak is allowed; it is not a Phase 3 blocker.
