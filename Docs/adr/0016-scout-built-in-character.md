---
status: accepted
date: 2026-09-19
supersedes: 0015
---

# Scout is the Built-in Character

The Phase 3 Built-in Character is an Aside-owned original robot, Package ID `scout`, display name Scout. It always ships, stays enabled, and becomes Selected when the previous selection is unavailable. Fox remains a debug fixture like Spider-Man; `fox` stays reserved. Rubber Ducky (ADR-015) is not the product face.

Scout is a cream rounded-box biped with a black visor, two pale eyes, a single red stripe, block legs, cylinder-and-block arms, and a ball-tipped antenna. Silhouette and turnaround: `Docs/research/scout-reference.jpg` (variant 1). That sheet is a model brief, not a third-party mesh. Author in Blender 5.2 + Blender MCP as original geometry. Do not trace WALL-E/EVE, Pixar extras, or the YouTube red-headphone tutorial robot.

## Rejected

- Rubber Ducky as the Built-in Character (ADR-015).
- Keep Fox as the shippable face.
- Concept variants Beam (treads) and Dot (yellow fin).
- Shipping a CC0 stock robot or the tutorial mesh as-is.
- Mixamo clips in the Package folder.

## Consequences

- Voice: dry checker. Short visit, looks in, names the break, leaves. Copy says Character, not pet.
- Manifest dialogue (draft):
  - `testAppearance`: "Checking the edge. That's the visit."
  - `workComplete`: "Work interval's done. Take the break."
  - `breakComplete`: "Break's over. Back to it."
  - `aside`: "A short look-in. The break still counts."
- Format `1` Package: `public/characters/scout/`, real Clips (idle, walk, talk). Idle is a small bob; talk is visor/eye squeeze plus a gesture; walk is a stubby step, not a tread roll. `visit` is `walk-on`.
- Fallback, reserved built-in ID, and Settings **Built-in** row move from Fox (and any ducky leftover) to `scout` when that Package exists. Until the GLB ships, Fox remains the runtime fallback.
- `rubber-ducky` is not the Built-in ID. Remove that Package once Scout is in.
- Capability language is decided in ADR-0017. Rest-pose Fallback, macOS, and unsigned artifacts stay later work.
