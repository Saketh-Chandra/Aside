# Aside handoff — Scout mesh refine and textures

## Next-session objective

Refine the **existing** Scout in `blender/scout.blend` with Blender MCP. Match worn toy-machine look from the texture sheet and the detailed model brief. Re-export a self-contained GLB with named `idle` / `walk` / `talk` Actions. Do not start over. Do not re-grill identity. Do not open `folio-2025.blend`. Do not start Package wiring yet.

Visual targets for this pass:

- Texture language: [`Docs/research/scout textures.png`](../research/scout%20textures.png)
- Construction / turnaround / exploded parts: [`Docs/research/scout-reference 2 more details .png`](../research/scout-reference%202%20more%20details%20.png)
- Locked silhouette (variant 1 only): [`Docs/research/scout-reference.jpg`](../research/scout-reference.jpg)

## Closed (do not restart)

Identity: [`Docs/adr/0016-scout-built-in-character.md`](../adr/0016-scout-built-in-character.md). Brief: [`Docs/handoff/2026-09-19_18-02_scout-character.md`](./2026-09-19_18-02_scout-character.md). First Blender slice: [`Docs/handoff/2026-09-19_18-09_scout-blender.md`](./2026-09-19_18-09_scout-blender.md). Import: [`Docs/adr/0014-managed-character-package-import.md`](../adr/0014-managed-character-package-import.md). License: [`blender/LICENSE.md`](../../blender/LICENSE.md).

This conversation already produced a working source and export:

- `blender/scout.blend` (Blender 5.2, Aside-owned original)
- `blender/scout.glb` (self-contained, one skin, Actions `idle` / `walk` / `talk`)

Fox remains the runtime fallback until `public/characters/scout/` exists.

## What the current model already has

Keep and improve this construction. Do not replace it with primitives from scratch.

- Cream rounded-box head with recessed black visor, two warm oval eyes, ball-tipped antenna in a socket
- Compact rounded torso, one muted-red stripe as a surface region (not a floating plate)
- Articulated dark joints: neck, shoulders, elbows, wrists, hips, knees
- Chunky cream thighs / lower legs / boots with painted red sole bands
- **Two-jaw pincer hands** (palm + main finger + opposing thumb). User rejected cube hands, dangling identical digits, and extra fingers. Do not add a third digit, human fingers, claws, or greebles.
- Named Clips already keyframed. Do not rebuild Actions unless a mesh change breaks them.
- Hidden backups exist in the blend (`SCOUT_BLOCKOUT_BACKUP`, `SCOUT_BOXY_BACKUP`, `SCOUT_HAND_BACKUP`, `SCOUT_RETIRED_PARTS`). Leave them hidden.

Materials already in the file (names to keep): `BODY_CREAM`, `ACCENT_RED`, `JOINT_CHARCOAL`, `VISOR_BLACK`, `EYES_EMISSIVE`.

## This session (refine + texture, still Blender-only)

1. Confirm Blender MCP is on `d:\Projects\play\aside\blender\scout.blend`, not folio-2025. Install: `C:\Program Files\Blender Foundation\Blende\blender-launcher.exe` (Blender 5.2).
2. Geometry polish only where the detailed sheet still disagrees: integrated red wrap on head/torso/feet, molded roundovers, antenna socket, neck clearance, pincer C-gap readable at ~200px. Do not reopen overall identity or proportions.
3. UV unwrap for a **single 0–1 tile** (no UDIM). The texture sheet’s UV layout is a brief, not an atlas to crop.
4. Author Aside-owned PBR maps matching the sheet: albedo, normal, roughness, metallic (mostly black / non-metal), AO, emissive eyes only. Subtle edge wear and tiny chips. No heavy rust, no grunge covering the character, no textures.com Special Content.
5. Sheet roughness targets (approx.): body 0.55–0.7, accent 0.5–0.65, joints 0.45–0.6, visor 0.15–0.25, eyes emission ~3–5, color `#FFF1BB`.
6. **Bake live modifiers into mesh before GLB export.** An earlier export dropped live Bevels and the body looked rectangular in viewers. Apply bevels/subdiv, keep armature last, then export. Re-import the GLB and confirm torso/limbs stay rounded.
7. Re-export `blender/scout.glb` (animations + skins, no cameras/lights, no external images). Keep Clip names exactly `idle`, `walk`, `talk`.

Leave Package folder, Built-in fallback swap, Rubber Ducky removal, and `THIRD_PARTY_ASSETS.md` for a later pass.

## Texture / art constraints

The PNG at `Docs/research/scout textures.png` is an in-repo **look target** (map types, wear amount, UV packing idea). It is not a licensed 4K texture pack. Recreate the look in Blender. Same for the detailed reference: model brief, not a mesh to trace.

Hands on the detailed sheet still show a simple block gripper. User later locked a **two-jaw pincer** (one vertical main finger, one shorter inward thumb, visible C-gap). Match the sheet’s wear and material, not its older hand silhouette.

## Do not reopen

Identity grill, folio-2025, folder Import, overlay placement, Pomodoro, Mixamo, rest-pose Fallback, Capability, macOS, CLI, Character Creator UI, starting Scout from a new cube, adding a third finger, making the body more rectangular.

## Required reading

- [`Docs/adr/0016-scout-built-in-character.md`](../adr/0016-scout-built-in-character.md)
- [`Docs/research/scout textures.png`](../research/scout%20textures.png)
- [`Docs/research/scout-reference 2 more details .png`](../research/scout-reference%202%20more%20details%20.png)
- [`Docs/research/scout-reference.jpg`](../research/scout-reference.jpg)
- [`Docs/CHARACTER_PACKAGE_FORMAT_0.md`](../CHARACTER_PACKAGE_FORMAT_0.md)
- [`blender/LICENSE.md`](../../blender/LICENSE.md)
- [`CONTEXT.md`](../../CONTEXT.md)

## Suggested skills

- `diagnosing-bugs` — if GLB roundovers vanish again, Clip names break, or UVs/materials fail in a viewer
- `domain-modeling` — only if wiring Scout later forces a glossary or contract change; identity is already in ADR-016
- Do **not** call `grilling` to reopen Scout’s look, name, voice, or hand digit count
