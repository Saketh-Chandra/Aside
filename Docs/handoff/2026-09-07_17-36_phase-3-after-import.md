# Aside handoff — After folder Import

## Next-session objective

Phase 3 folder Import is in. Do not restart it. Do not implement rest-pose Fallback.

Continue Phase 3 in order: **original Character** next, then Capability only after Import and that Character prove real variation. Not macOS, not unsigned artifacts, not a Character Creator UI.

## Closed this conversation (do not restart)

Windows folder Import shipped. Contract: `Docs/CHARACTER_PACKAGE_FORMAT_0.md`, `Docs/adr/0014-managed-character-package-import.md`. Summary: `docs/handoff/2026-09-07_09-09_phase-3-folder-import.md`.

Local Import-test fixture (gitignored): `.characters/spider/`. Package ID is `spider`, not `spider-man` (`spider-man` is reserved for the debug built-in). Import the `spider` folder, not `.characters` itself.

## Deferred — rest-pose Fallback (not next)

Creators will often have a GLB with no Clips. Format 0 still requires a named idle Clip in the model, so those Packages fail Import with `idle_clip_missing`.

Agreed direction, **later**, as an extension of `Docs/adr/0012-clip-fallback-to-idle.md`, not Capability language and not a new Manifest Format:

- GLB has animation names → idle must exist; missing walk/talk still Fall back to idle.
- GLB has **zero** animation names → rest pose is idle; walk/talk Fall back to that still pose; Import **warns**, does not reject.
- GLB has clips but idle is missing → still fail.
- Do not put Mixamo, auto-downloaded Clips, or Package code in Aside. Real walk/talk stay an authoring step outside the app.
- Fox / a shippable original Character keep real Clips. Rest-pose is for imported still meshes.

Do not inspect or repair the MFF Spider-Man GLB. Do not treat MFF corruption or other still Sketchfab meshes as the next slice.

## Do not reopen

Overlay placement, Pomodoro, random skip-and-reschedule, Vite 32GB GLB scan, engine-wide up-axis, Spider-Man swing/orientation, MFF file inspection, Capability language, macOS parity, CLI, Character Creator UI.

## Required reading

- `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md` (Phase 3: Import → original Character → Capability)
- `docs/handoff/2026-09-07_09-09_phase-3-folder-import.md`
- `Docs/CHARACTER_PACKAGE_FORMAT_0.md`
- `Docs/adr/0012-clip-fallback-to-idle.md`
- `Docs/adr/0014-managed-character-package-import.md`
- `THIRD_PARTY_ASSETS.md`

## Suggested skills

- `domain-modeling` — if the original Character forces glossary or Package-contract changes
- `diagnosing-bugs` — if Import, asset loading, or Appearances regress while adding the original Character
- `grilling` — if a new Character or rest-pose Fallback plan needs a design stress-test before coding
