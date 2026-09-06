---
status: accepted
date: 2026-09-06
---

# On-disk Package is the runtime source of truth

A Package is a versioned folder that supplies exactly one Character: Manifest plus assets. Fox ships as an in-repo Package the runtime loads. Spider-Man is a second development-only Package, not a distributed Character. Aside still owns Scenes; Packages do not contain code, Triggers, or schedules.

ADR-007 already treats Characters as data described by Manifests. Keeping Fox as `fox.ts` while calling the unit a Package would make the glossary a lie and teach the next slice the wrong loading path. Phase 3 folder import then copies into app data; it should not be the first time a Manifest is read from disk.

Rejected: an in-code fixture documented as “the Package until import”; bundler-imported JSON with no folder; dual on-disk files that must stay in sync with TypeScript objects. Debug builds pick among loaded Packages from the tray; release Appearances always use Fox.

## Consequences

- Manifest format `0` lives on disk next to the model. `idle`, `walk`, and `talk` are required Action keys. Optional dialogue uses Scene-owned names, not Trigger ids.
- Capability language stays out until Phase 3. Missing Clips follow ADR-0012, not a different Scene.
- Spider-Man GLBs live in `Docs/asserts/` (development-only; do not ship). The MFF model is the one with multiple Clips for the development Package.
- Standing orientation is Package Presentation (ADR-0013), not an engine camera fix.
- Do not let Tailwind/Vite scan `Docs/asserts` GLBs. That scan allocated ~32GB and killed the Vite process while `aside.exe` stayed in Task Manager.
