# Aside handoff — Start Capability language

## Next-session objective

Start Phase 3 **task 6 only**: declarative Capability language. Grill the design before coding. Do not finish Phase 3 in one chat.

Import and the original Character are closed. The user ran Aside on 2026-10-03 and confirmed Scout appears on stage.

## Closed (do not restart)

- Phase 1 Appearance lifecycle and Phase 2 daily utility.
- Windows folder Import: `Docs/handoff/2026-09-07_09-09_phase-3-folder-import.md`, `Docs/adr/0014-managed-character-package-import.md`, `Docs/CHARACTER_PACKAGE_FORMAT_0.md`.
- Scout is the Built-in Character: `Docs/handoff/2026-09-29_01-46_scout-builtin.md`, `Docs/adr/0016-scout-built-in-character.md`. Package: `public/characters/scout/`. Runtime fallback / reserved Built-in ID: `scout`. Fox and Spider-Man stay debug-only.
- Rubber Ducky is a superseded prototype and is not shipped.

Do not reopen: Scout identity, folder Import, overlay placement, Pomodoro, random skip-and-reschedule, engine-wide up-axis, Spider-Man swing/orientation, Mixamo, folio-2025.

## This slice

Roadmap contract (do not invent a second one): `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md` Phase 3.

- The engine selects a required Capability.
- The Package supplies a bounded compatible Scene/variant.
- Packages still cannot define Triggers or schedules, execute code, or own a plugin runtime.

`CONTEXT.md` does not yet define Capability. **Action** currently *avoids* the word “capability”; **Fallback** currently *avoids* “capability fallback”. Resolve that language in the grill and update the glossary when the term is settled. `Docs/ASIDE_NAMING_SYSTEM.md` still says not to insert Capability into the Trigger → Scene → Appearance chain as if Packages owned it — keep that boundary.

Format `0` is strict. A new Manifest field likely needs a new Manifest Format, not silent extras on format `0`. Confirm that in the grill.

Scout textures, rest-pose Fallback (zero-clip GLB), macOS, unsigned artifacts, CLI, Character Creator UI, and AI-harness skills are **not** this slice.

## Not this slice

- macOS parity
- Unsigned alpha artifacts, first-run OS-warning docs, diagnostic-log export, alpha checklist
- Rest-pose Fallback, Scout mesh/texture polish
- SQLite, Appearance history, mixed-DPI extra monitors
- CLI executable, Character Creator UI, official agent skills, voice, SFX, marketplace, Package code

Those stay later Phase 3 or Phase 5 as already sequenced.

## Required reading

- `.cursor/plans/aside-three-phase-roadmap_ef6afbea.plan.md` (Phase 3 Capability paragraph and exit gate)
- `Docs/handoff/2026-09-29_01-46_scout-builtin.md` (Scout Built-in closed)
- `Docs/CHARACTER_PACKAGE_FORMAT_0.md`
- `Docs/adr/0012-clip-fallback-to-idle.md` (Clip Fallback is not Capability Fallback)
- `Docs/adr/0014-managed-character-package-import.md`
- `Docs/adr/0016-scout-built-in-character.md`
- `CONTEXT.md` / `Docs/ASIDE_NAMING_SYSTEM.md`
- `THIRD_PARTY_ASSETS.md`

## Suggested skills

- `grilling` — first. Capability is unset; stress-test vocabulary, engine-vs-Package ownership, Manifest Format, and Fallback before writing schema or code. Do **not** use it to reopen Scout’s look, name, or voice.
- `domain-modeling` — when the grill locks Capability vs Action vs Fallback; update `CONTEXT.md` immediately.
- `diagnosing-bugs` — if Capability selection or Manifest changes regress Appearances, Import, or Scout load.
