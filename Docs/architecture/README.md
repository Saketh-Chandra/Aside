# Architecture docs

Start with:

1. [../adr/0022-first-run-onboarding.md](../adr/0022-first-run-onboarding.md), accepted and built. Standalone 5-step skippable onboarding window, `settings.json` schema v5, `--no-onboarding` headless CLI flag, and automatic-visit gating.
2. [../adr/0025-personal-reminders.md](../adr/0025-personal-reminders.md), accepted and built. Personal reminders with the person's text, local date and time, and Recent visits named by that text. Manifest Format 4 stays unchanged.
3. [../adr/0024-schedules-and-reminders.md](../adr/0024-schedules-and-reminders.md), accepted and built. Water and take-a-break Reminders, Away, Visit outcomes, and Recent visits. Format 4 adds Dialogue keys for those two Triggers. Formats 1 to 3 stay valid.
4. [../adr/0023-public-aside-command.md](../adr/0023-public-aside-command.md), accepted and built. Public `aside` CLI and agent skill for local control, Package checking, and authoring.
5. [../adr/0020-visit-waits-for-whole-plays.md](../adr/0020-visit-waits-for-whole-plays.md), accepted and built. Visits wait for whole Plays. Format 3 records Play counts. Formats 1 and 2 stay valid.
6. [../adr/0019-release-appearance-surface-at-idle.md](../adr/0019-release-appearance-surface-at-idle.md), accepted and built. Aside destroys the Appearance overlay window when Idle.
7. [../adr/0018-settings-authored-package-and-line-catalog.md](../adr/0018-settings-authored-package-and-line-catalog.md), accepted and built. Authoring a Package from a GLB in Settings and fallback Line catalog sentences. Format 2 adds Dialogue sentence lists.
8. [../adr/0017-capability-selects-scene-variant.md](../adr/0017-capability-selects-scene-variant.md). Aside selects a published Scene variant. Format 1 replaces Format 0.
9. [../adr/0016-scout-built-in-character.md](../adr/0016-scout-built-in-character.md). Built-in Character identity (Scout). Silhouette brief in [../research/scout-reference.jpg](../research/scout-reference.jpg).
10. [../DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md). Frameless or overlay window chrome, OKLCH tokens, dithering/glass accents, and accessibility overrides.
11. [../../CONTEXT.md](../../CONTEXT.md), [../ASIDE_BRAND_CONTEXT.md](../ASIDE_BRAND_CONTEXT.md), and [../ASIDE_NAMING_SYSTEM.md](../ASIDE_NAMING_SYSTEM.md). Domain glossary, brand philosophy, and product/code naming.
12. [../CHARACTER_PACKAGE_FORMAT_1.md](../CHARACTER_PACKAGE_FORMAT_1.md) through [FORMAT_4](../CHARACTER_PACKAGE_FORMAT_4.md). Authoring and Import validation contracts.

## Conceptual runtime chain

From [../ASIDE_NAMING_SYSTEM.md](../ASIDE_NAMING_SYSTEM.md):

```text
Trigger (cue)
   ↓
Capability (Aside selects the requirement)
   ↓
Scene variant (Aside selects one the Package listed)
   ↓
Appearance (entrance → moments → exit)
   ↓
Character (from Package)
   ↓
Moment(s)
```

## Deferred

- [../adr/0021-scene-studio.md](../adr/0021-scene-studio.md), Scene Studio (future work).
- Windows code signing, Microsoft Store (MSIX) packaging, and `winget` distribution.
- Dedicated app logo and icon set replacing the default Tauri 2 icons.

## Early planning docs

- [PROJECT_CONTEXT.md](PROJECT_CONTEXT.md), [CODING_AGENT_HANDOFF.md](CODING_AGENT_HANDOFF.md), and [ARCHITECTURE_DECISIONS.md](ARCHITECTURE_DECISIONS.md) preserve early implementation history. Prefer [CONTEXT.md](../../CONTEXT.md) and [../adr/](../adr/) for current behavior.
- [tauri-2-monitor-work-area.md](tauri-2-monitor-work-area.md) and [tauri-2-tray-events-lifecycle.md](tauri-2-tray-events-lifecycle.md) record Tauri 2 platform notes.
