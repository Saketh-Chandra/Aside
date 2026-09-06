---
status: accepted
date: 2026-09-06
---

# Missing Clips fall back to idle; a missing idle Clip fails

The Manifest requires `idle`, `walk`, and `talk`. If a mapped Clip is absent from the loaded model, play the idle Clip. If the idle Clip is also absent, fail the Appearance.

Phase 1 failed the Appearance whenever any mapped Clip was missing. That made a second Package unusable unless its GLB exposed every Action name. Phase 2 needs two Manifests to present the same Scenes; Fallback is Clip substitution, not a Capability-selected Scene variant.

Rejected: omitting walk/talk from the schema; skipping the Scene beat that needs the missing Action; keeping fail-on-missing-Clip and only proving Packages that already map every Clip. Those either hide incomplete Packages, change blocking, or block Spider-Man until its asset is complete.

## Consequences

- Scene selection stays Trigger + Stage. Fallback does not pick a different Scene.
- Fox may keep mapping `talk` to the same Clip as `idle`; that is an author choice, not engine Fallback.
- Tests that currently require a throw on a missing `walk` Clip must expect idle Fallback instead. A missing idle Clip still throws.
