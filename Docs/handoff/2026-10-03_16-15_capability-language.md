# Aside handoff — Manifest Format 1 is in

## Next-session objective

Capability language is implemented. Do not re-grill it. Do not restart Import or Scout. Later Phase 3 work is macOS, unsigned artifacts, or rest-pose Fallback — pick one slice.

## Closed this conversation

Manifest Format `1` replaces Format `0`. Record: `Docs/adr/0017-capability-selects-scene-variant.md`. Contract: `Docs/CHARACTER_PACKAGE_FORMAT_1.md`.

- A Package lists `visit` as `walk-on`, `in-place`, or both. Aside prefers `walk-on`.
- `walk-on` slides in on one travel Clip from the Stage side, speaks, and slides out. `in-place` stands, speaks, and the Appearance ends.
- Import requires the idle Clip. `walk-on` also requires the walk Clip in the model. A missing talk Clip still plays idle. Playback does not switch variants.
- Scout, Fox, and Spider-Man ship as Format `1` with `walk-on` only. Format `0` Packages fail validation, including copies already in app data.

## Not this slice

- Rest-pose Fallback, macOS, unsigned artifacts, CLI, Character Creator UI.
- A new Scene variant, per-side Clips, model mirroring, root-motion entrances, Package-authored beat sequences, or Package code.

## Required reading

- `Docs/adr/0017-capability-selects-scene-variant.md`
- `Docs/CHARACTER_PACKAGE_FORMAT_1.md`
- `CONTEXT.md` / `Docs/ASIDE_NAMING_SYSTEM.md`
