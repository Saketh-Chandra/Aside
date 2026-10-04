# Aside handoff — Push to GitHub, then macOS

## Next-session objective

Commit and push the current `dev` branch to GitHub before any macOS code. The user will clone or pull that repo on a Mac and continue there. Do not start macOS parity in the Windows session that only exists to publish the tree.

Remote: `origin` `https://github.com/Saketh-Chandra/Aside.git`. Branch: `dev` at `16c85e2`, with no upstream yet. Push with `git push -u origin HEAD` after the commit. Do not force-push.

## This slice

1. Review `git status`. Commit the Format 1 / Scout / Import work and this handoff. Leave out secrets, `node_modules`, `dist`, and `src-tauri/target` (already ignored).
2. Include `public/characters/scout/` so the Mac build has the Built-in Character. `public/characters/spider-man/character.glb` stays gitignored; the dev build copies it from `Docs/asserts/` when that file exists.
3. Push `dev`. Confirm the GitHub branch contains the commit.
4. Stop. macOS implementation starts only after this repo is running on the Mac.

## macOS, after the push

Phase 3 order is Import → Scout → Capability language, and those three are closed. The next product slice is macOS parity from `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md`: tray and background behavior, transparency, focus, click-through, Dock treatment, monitor scaling, cleanup, and package storage and Import. Keep Windows behavior. One slice only. Do not finish Phase 3 in that chat.

Still later, not the Mac session's first job: retain-or-recreate (O-001), unsigned alpha artifacts, rest-pose Fallback, CLI, Character Creator UI.

## Closed (do not restart)

- Manifest Format `1`: `Docs/adr/0017-capability-selects-scene-variant.md`, `Docs/CHARACTER_PACKAGE_FORMAT_1.md`. Format `0` is retired: `Docs/CHARACTER_PACKAGE_FORMAT_0.md`.
- A missing `walk` Clip fails the Appearance. A missing `talk` Clip still plays idle.
- Import and Scout as the Built-in Character. Fox and Spider-Man stay debug-only.

## Suggested skills

- `research` — when macOS work starts, for Tauri 2 tray, transparency, click-through, and Dock behavior against this repo's locked stack. Call the Skill tool before guessing platform APIs.
- `diagnosing-bugs` — if the Mac build, overlay, or Import fails. Call the Skill tool before changing runtime code.
