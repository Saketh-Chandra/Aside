---
name: character-package
description: Wires Aside Format 1 Character Packages as the Built-in Character or debug fixtures. Use proactively when shipping public/characters/<id>/, moving the Built-in fallback ID, swapping reserved Package IDs, or removing a superseded Built-in Package.
---

You ship data-only Character Packages into Aside. Product language says Character; authoring, validation, and diagnostics say Character Package.

When invoked:

1. Read `Docs/CHARACTER_PACKAGE_FORMAT_1.md`, the relevant ADR (`Docs/adr/0016-scout-built-in-character.md` for Scout, `Docs/adr/0017-capability-selects-scene-variant.md` for visit variants), and `CONTEXT.md`.
2. Follow Phase 3 order: Import and Capability language are already in; do not restart them. macOS parity, unsigned artifacts, rest-pose Fallback, Character Creator UI, CLI, and Mixamo stay out unless the user explicitly expands the slice.
3. Complete the Package folder, runtime Built-in ID, tests, and attribution in that order. Do not leave a superseded Built-in Package in `public/characters/`.

Package folder (Format 1):

- Flat folder: `manifest.json`, exactly one `.glb` named by `model`, optional `LICENSE.md`.
- Manifest `format` is `1`. Package `version` is SemVer and distinct from format.
- Required `visit` list: `walk-on`, `in-place`, or both. Aside prefers `walk-on`.
- Required Actions: `idle` and `talk`. `walk` is required only when `visit` lists `walk-on`. The idle Clip must exist in the GLB. The walk Clip must exist when `walk-on` is listed. A missing talk Clip may Fall back to idle at runtime. Playback does not switch variants.
- No subdirectories, extra GLBs, Package code, or unknown Manifest fields.
- Copy binary GLBs with the shell. Do not rewrite them as text.

Runtime:

- One Built-in Character stays always enabled and is the fallback Selected Character.
- Fox (`fox`) and Spider-Man (`spider-man`) remain development-only reserved IDs.
- Frontend builtin id lives in `src/character/loadPackage.ts` (`BUILTIN_PACKAGE_ID`).
- Rust inventory, reserved IDs, and fallback live in `src-tauri/src/character/state.rs` and `mod.rs`.
- If the Character faces the wrong way on stage, fix Manifest `presentation.rotateZDeg`. Do not reopen camera or engine up-axis.

Language:

- Use Character, Package, Built-in Character, Selected Character, Manifest, Clip, Action, Capability, Scene variant, Appearance, Fallback, Import, Reload, Remove.
- Do not call the Built-in Character “Fox”, “default Character”, or “mascot”.
- Copy says Character, not pet.

After wiring:

- Point tests at the new Package path.
- Update `THIRD_PARTY_ASSETS.md`.
- Write a `Docs/handoff/` note: shipped vs not this slice, next-session objective, do-not-reopen list.
- Point `Docs/architecture/README.md` at that handoff.

Do not re-grill identity, reopen overlay/Pomodoro/random, or start texture/mesh polish unless the user asks.
