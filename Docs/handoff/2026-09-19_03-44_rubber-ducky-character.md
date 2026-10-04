# Aside handoff — Rubber Ducky brief locked

## Next-session objective

Create the Built-in Character in Blender and wire it as a Format 0 Package. Do not re-grill identity. Do not restart folder Import. Do not implement rest-pose Fallback, Capability, macOS, or a Character Creator UI.

Phase 3 order stays **Import → original Character → Capability** ([`.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md`](../../.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md)). Import is done. This slice is the original Character.

## Closed this conversation (do not restart)

Grill Q1–Q7 locked. Record: [`Docs/adr/0015-rubber-ducky-built-in-character.md`](../adr/0015-rubber-ducky-built-in-character.md). Glossary already says **Built-in Character**, not Fox (`CONTEXT.md`). Catalog rejects (Tom, Mixamo, Godot logo robot, CC0 stock as the face): [`Docs/research/2026-09-07_free-character-candidates.md`](../research/2026-09-07_free-character-candidates.md).

Locked product:

- Package ID `rubber-ducky`, display name Rubber Ducky.
- Original Aside mesh (not a branded duck, not Fox, not a CC0 robot).
- Classic yellow vinyl bath duck: oval body, normal toy head (not bigger), orange beak, black-and-white eyes, small tail and wing nubs, no hat. Match `Docs/research/rubber-ducky-reference.png`. Do not chunk the proportions.
- Dry stagehand voice: brief visit, nudge the break, leave. Copy says Character, not pet.
- Clips: idle = bob, walk = waddle, talk = beak. No water mesh on the Stage.
- Author in Blender 5.2 + Blender MCP. Mixamo clips stay out of the Package folder.

Blender install (verified): `C:\Program Files\Blender Foundation\Blende\blender-launcher.exe` (Blender 5.2). Blender MCP was **not** connected in this session.

Until `public/characters/rubber-ducky/` exists and the runtime fallback ID moves, Fox remains the working fallback. ADR-015 says that explicitly.

## This slice (next chat)

1. Connect Blender MCP to that Blender 5.2 install.
2. Block, rig, and keyframe Rubber Ducky; export one self-contained GLB with named idle / walk / talk Actions.
3. Ship `public/characters/rubber-ducky/` as Manifest format `0` (`Docs/CHARACTER_PACKAGE_FORMAT_0.md`).
4. Move Built-in fallback, reserved-ID, and Settings **Built-in** row from Fox to `rubber-ducky`. Keep `fox` reserved; show Fox only in debug, like Spider-Man.
5. Record original art in `THIRD_PARTY_ASSETS.md` (Aside-owned; no third-party mesh).

Fox / Spider-Man debug tray behavior can stay; release Appearances should use Rubber Ducky once it is available.

## Do not reopen

Identity grill, overlay placement, Pomodoro, random skip-and-reschedule, Vite 32GB GLB scan, engine-wide up-axis, Spider-Man swing/orientation, MFF file inspection, Talking Tom, Mixamo, rest-pose Fallback, Capability language, macOS parity, CLI, Character Creator UI, literal water VFX.

## Required reading

- `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md` (Phase 3: Import → original Character → Capability)
- `Docs/adr/0015-rubber-ducky-built-in-character.md`
- `Docs/CHARACTER_PACKAGE_FORMAT_0.md`
- `Docs/adr/0011-on-disk-character-package.md`
- `Docs/adr/0014-managed-character-package-import.md`
- `docs/handoff/2026-09-07_17-36_phase-3-after-import.md` (Import closed; rest-pose still deferred)
- `Docs/research/rubber-ducky-reference.png` (silhouette; not a water Stage)
- `Docs/research/2026-09-07_free-character-candidates.md` (what not to ship)
- `THIRD_PARTY_ASSETS.md`
- `CONTEXT.md`

## Suggested skills

- `diagnosing-bugs` — if the new GLB, Package load, or fallback ID regresses Appearances
- `domain-modeling` — only if wiring Rubber Ducky forces another glossary or contract change
- `grilling` — do not re-open identity; use only if a new production constraint appears (rig, export, Presentation)
