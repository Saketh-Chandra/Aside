# Aside handoff — Scout brief locked

## Next-session objective

Create Scout in a **new** Aside Blender file and wire it as a Format 0 Package. Do not re-grill identity. Do not open `folio-2025.blend`. Do not restart folder Import. Do not implement rest-pose Fallback, Capability, macOS, or a Character Creator UI.

Phase 3 order stays **Import → original Character → Capability**. Import is done. This slice is the original Character.

## Closed this conversation (do not restart)

Identity grill locked. Record: [`Docs/adr/0016-scout-built-in-character.md`](../adr/0016-scout-built-in-character.md). ADR-015 (Rubber Ducky) is superseded. Glossary already says **Built-in Character**, not Fox (`CONTEXT.md`).

Locked product:

- Package ID `scout`, display name Scout.
- Cream rounded-box biped, black visor, two pale eyes, one red stripe, block legs, cylinder-and-block arms, ball-tipped antenna. Match `Docs/research/scout-reference.jpg` variant 1. Beam and Dot are out.
- Original Aside mesh. Do not trace WALL-E, EVE, Pixar extras, or the YouTube red-headphone tutorial robot.
- Dry checker voice: brief visit, look in, name the break, leave.
- Clips: idle = small bob; walk = stubby step; talk = visor/eye squeeze plus a gesture.
- Author in Blender 5.2 + Blender MCP. Mixamo clips stay out of the Package folder.

Blender install: `C:\Program Files\Blender Foundation\Blende\blender-launcher.exe` (Blender 5.2). MCP must target a new `blender/scout.blend`, not folio-2025.

Until `public/characters/scout/` exists, Fox remains the working fallback.

## This slice (next)

1. New Aside blend `blender/scout.blend`. Block, rig, and keyframe Scout; export one self-contained GLB with named idle / walk / talk Actions.
2. Ship `public/characters/scout/` as Manifest format `0`.
3. Move Built-in fallback, reserved-ID, and Settings **Built-in** row from Fox to `scout`. Keep `fox` reserved; show Fox only in debug, like Spider-Man.
4. Remove the Rubber Ducky Package leftover.
5. Record original art in `THIRD_PARTY_ASSETS.md`.

## Do not reopen

Identity grill, overlay placement, Pomodoro, random skip-and-reschedule, Vite 32GB GLB scan, engine-wide up-axis, Spider-Man swing, Talking Tom, Mixamo, rest-pose Fallback, Capability language, macOS parity, CLI, Character Creator UI, folio-2025.

## Required reading

- `Docs/adr/0016-scout-built-in-character.md`
- `Docs/research/scout-reference.jpg`
- `Docs/CHARACTER_PACKAGE_FORMAT_0.md`
- `Docs/adr/0014-managed-character-package-import.md`
- `docs/handoff/2026-09-07_17-36_phase-3-after-import.md`
- `CONTEXT.md`
