---
status: accepted
date: 2026-10-03
---

# Aside selects a published Scene variant

A Capability is an Aside-owned requirement for an Appearance. The Package lists the Scene variants that can meet it, and Aside selects one. Packages do not invent Triggers, schedules, Scenes, or code.

The first Capability is `visit`. Every current Trigger requires it. The variants are `walk-on` and `in-place`. Aside prefers `walk-on` when the Package lists it and Import has accepted it. `walk-on` slides the Character in from the Stage side on one travel Clip, speaks, and slides out. `in-place` is already at the rest spot, plays idle, speaks, and the Appearance ends. The Action key stays `walk`: it is the Clip played while Aside moves the Character, and that Clip may be a walk, a swing, or another in-place performance. Aside owns the path. The travel Clip does not carry the Character across the Stage.

Manifest Format `1` replaces Format `0`. Format `1` requires a `visit` list of `walk-on`, `in-place`, or both. `idle` and `talk` mappings are always required. `walk` is required only when `walk-on` is listed. Import accepts `in-place` only when the idle Clip is in the model, and `walk-on` only when idle and walk are in the model. A missing talk Clip plays idle during the line. Playback does not switch variants. An empty list fails Import.

A swing, a web, a laser, or a glowing blade is a Clip and meshes in the GLB. A beat that leaves the model, such as cracking the desktop, exists only after Aside publishes a variant that requests it. Agents author Packages against that published contract.

## Rejected

- Infer the variant from which Clips exist, or drop from `walk-on` to `in-place` when the walk Clip is missing. Fallback stays inside the selected variant.
- Keep Format `0` and add an optional field, or keep reading Format `0` as an implicit `walk-on`. Format `1` replaces Format `0`.
- One Clip per Stage side, or mirroring the model to face the direction of travel.
- A Scene variant per fantasy (`swing-in`, `smash-in`), a Package-authored beat sequence, or Package code.
- Letting the GLB's root motion, camera, or effects own the entrance.

## Consequences

- ADR-0012 still covers a missing talk Clip. It does not select a Scene variant. A `walk-on` Package whose walk Clip is absent fails Import instead of sliding on idle.
- Scout and Fox declare `walk-on` only when they move to Format `1`. List order is ignored. Omitting `walk-on` is how a Character stands still even if a travel Clip is in the model. An `in-place` Character still appears for every current Trigger.
- Dialogue and Presentation are unchanged. A model with no Clips still fails Import. Rest-pose Fallback stays later work.
- Format `0` is superseded. Aside reads Format `1` only. Installed Format `0` Packages fail validation until they are rewritten.
- macOS, unsigned artifacts, the CLI, and a Character Creator UI stay out of this slice.
