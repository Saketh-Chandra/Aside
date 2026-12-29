# Aside Documentation

Documentation index for Aside (`v1.0.0-beta.1`), a Tauri 2, Rust, and Three.js desktop app where a 3D character steps onto your screen to remind you to drink water, stand up, and walk away from your desk. Then it leaves.

Start at the root [README.md](../README.md) for product overview, install notes, agent skill setup, and build instructions.

## Canonical references

| Document | Purpose |
| --- | --- |
| [../CONTEXT.md](../CONTEXT.md) | Canonical domain glossary (product and lifecycle vocabulary) |
| [ASIDE_BRAND_CONTEXT.md](ASIDE_BRAND_CONTEXT.md) | Meaning and philosophy behind the name **Aside** |
| [ASIDE_NAMING_SYSTEM.md](ASIDE_NAMING_SYSTEM.md) | Product and code naming conventions |
| [DESIGN_LANGUAGE.md](DESIGN_LANGUAGE.md) | Visual tokens, window chrome, dithering/glass, and accessibility rules |
| [../THIRD_PARTY_ASSETS.md](../THIRD_PARTY_ASSETS.md) | Source, license, and attribution ledger for bundled and dev-only assets |
| [media/README.md](media/README.md) | Screenshot and demo GIF shot list for the root README |

## Character Package contracts

| Format | Document | Status |
| --- | --- | --- |
| Format 4 | [CHARACTER_PACKAGE_FORMAT_4.md](CHARACTER_PACKAGE_FORMAT_4.md) | Current (adds `water` and `takeBreak` Dialogue keys) |
| Format 3 | [CHARACTER_PACKAGE_FORMAT_3.md](CHARACTER_PACKAGE_FORMAT_3.md) | Supported (whole-Play counts) |
| Format 2 | [CHARACTER_PACKAGE_FORMAT_2.md](CHARACTER_PACKAGE_FORMAT_2.md) | Supported (Dialogue sentence lists) |
| Format 1 | [CHARACTER_PACKAGE_FORMAT_1.md](CHARACTER_PACKAGE_FORMAT_1.md) | Supported (baseline Import contract) |
| Format 0 | [CHARACTER_PACKAGE_FORMAT_0.md](CHARACTER_PACKAGE_FORMAT_0.md) | Superseded (rejected by validator) |

## Architecture & decisions

- [architecture/README.md](architecture/README.md), current architecture summary and ADR reading order
- [adr/](adr/), Architecture Decision Records (`0008` through `0025`)
  - [0016: Scout Built-in Character](adr/0016-scout-built-in-character.md)
  - [0017: Capability selects Scene variant](adr/0017-capability-selects-scene-variant.md)
  - [0018: Settings-authored Package & Line catalog](adr/0018-settings-authored-package-and-line-catalog.md)
  - [0019: Release Appearance surface at Idle](adr/0019-release-appearance-surface-at-idle.md)
  - [0020: Visit waits for whole Plays](adr/0020-visit-waits-for-whole-plays.md)
  - [0021: Scene Studio](adr/0021-scene-studio.md) (deferred)
  - [0022: First-run onboarding](adr/0022-first-run-onboarding.md)
  - [0023: Public `aside` command](adr/0023-public-aside-command.md)
  - [0024: Schedules and Reminders](adr/0024-schedules-and-reminders.md)
  - [0025: Personal reminders](adr/0025-personal-reminders.md)
- [research/](research/), performance measurements and character reference briefs

## Historical documents

`architecture/PROJECT_CONTEXT.md`, `architecture/CODING_AGENT_HANDOFF.md`, and `architecture/ARCHITECTURE_DECISIONS.md` capture early pre-ADR planning context. When they differ from [CONTEXT.md](../CONTEXT.md) or [adr/](adr/), the glossary and accepted ADRs win.

Internal session handoff notes (`Docs/handoff/`) are gitignored and kept locally only.
