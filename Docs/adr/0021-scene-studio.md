---
status: proposed
date: 2026-11-27
---

# Scene Studio (draft)

Draft. Nothing here is decided. It records the idea so a later grill can settle it.

Today every Character performs the same Scene: the entrance Clip, the talk Clip, then the entrance Clip again, each for a whole number of Plays ([ADR 0020](0020-visit-waits-for-whole-plays.md)). A Scene Studio would let a person, or an AI harness acting for them, build a Scene as a chain of steps. Example: Spider-Man swings in from the air, smashes something, says his line, and swings away.

The Studio could live in Settings, in a store, or behind the public control CLI. That CLI ships first with what a person can already do in the app. The Studio adds its own commands later.

## Deferred

The Studio waits. Water and take-a-break visits come first, using today's visit, and a few people run Aside for a week or two. That tests whether a Character gets attention a notification does not. Return to the Studio when one of these shows up:

- People keep Aside running but call visits repetitive, or start dismissing them faster.
- Each kind of visit wants its own feel, so one shape no longer fits water, break, and Pomodoro visits.
- People other than the author want to make Characters and ask for their own entrances or performances.

A smaller step comes first: Aside publishes a few more Scene variants itself, such as a different visit for water, which [ADR 0017](0017-capability-selects-scene-variant.md) already allows. The full Studio follows only if variety turns out to matter.

## What it would reverse

- [ADR 0017](0017-capability-selects-scene-variant.md) rejected a Package-authored beat sequence and a Scene variant per fantasy (`swing-in`, `smash-in`). It says a beat that leaves the model, such as cracking the desktop, exists only after Aside publishes a variant that requests it.
- [ADR 0020](0020-visit-waits-for-whole-plays.md) rejected a beat list in the Package and left chains of Scenes for later.

## Open questions

- Who owns a built Scene: the Package, this installation, or a separate shareable file?
- What is a step: an Action for a number of Plays, a move along the Stage, a line, or a beat beyond the model?
- Which beats beyond the model, like the smash, does Aside publish, and what may they do to the desktop?
- Does a built Scene replace `walk-on` and `in-place`, or become another Scene variant beside them?
- Can one Character have several Scenes, and which Trigger picks which?
- Does Send away still end any Scene at any step?
- Which Manifest Format records it, and do older formats stay valid?
- What does the glossary call a built Scene? The glossary says Scene variants belong to Aside.
