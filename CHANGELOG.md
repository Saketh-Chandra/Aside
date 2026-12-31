# Changelog

All notable changes to Aside live in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

- Planned: Windows code signing, Microsoft Store (MSIX) evaluation, and `winget` distribution.
- Planned: custom animations and optional bundling evaluation for Fox (CC BY 4.0).

## [1.0.0-beta.1]

The first open-source beta will include unsigned Windows (NSIS) and macOS builds on GitHub Releases.

### Added
- **First-run onboarding.** Standalone 5-step skippable window introducing Scout, defaults, `aside` skill setup, and startup preferences. Automatic visits wait until onboarding finishes or gets skipped. See [ADR 0022](Docs/adr/0022-first-run-onboarding.md).
- **Public `aside` CLI and agent skill.** Local control for visits, Pomodoro, Characters, validation (`aside check`), authoring (`aside author`), settings, Line catalog, Personal reminders, Recent visits, diagnostic logs, and skill install for Cursor, Claude Code, and Codex with text and `--json` outputs. See [ADR 0023](Docs/adr/0023-public-aside-command.md).
- **Schedules and Personal reminders.** Water and take-a-break Reminders, Away detection, Personal reminders with exact user text, Visit outcomes, and seven-day paginated Recent visits. See [ADR 0024](Docs/adr/0024-schedules-and-reminders.md) and [ADR 0025](Docs/adr/0025-personal-reminders.md).
- **Character Packages (Format 1).** Import, Reload, Disable, Remove, select, and in-app authoring from a GLB with validation diagnostics, Play counts, Dialogue sentence lists (including `water` and `takeBreak`), and clip fallback rules. Pre-beta formats `0`–`4` were consolidated into a single Format `1` spec (`Docs/CHARACTER_PACKAGE_FORMAT.md`).
- **Line catalog.** Aside-owned fallback sentences with add, edit, and remove in Settings.
- **Multi-monitor Stage placement.** Choose the primary display, pin a display, or follow the cursor at the start of each visit. The Stage adjusts to each display’s scale and falls back to the primary display if the pinned display disconnects. See [ADR 0026](Docs/adr/0026-multi-monitor-stage-placement.md).
- **Live Stage preview.** Onboarding and General settings share the same live preview so you can see where the Character will appear as you adjust placement.
- **Settings shell and design language.** Frameless or overlay titlebar, 7 Settings tabs, 3D Character previews, `System`, `Light`, and `Dark` themes, and accessibility media overrides.
- **App logo and icon set.** Added the Cobalt Rim logo, desktop app icons, social preview, and light/dark/template tray icons replacing the default Tauri icons.
- **GitHub CI/CD.** Checks (`bun run check`, `bun test`, `bun run build`, `cargo test`) and a draft GitHub pre-release workflow for tagged builds.

### Changed
- **Release notes link.** Settings, General, Advanced & diagnostics, Release notes now opens the tagged GitHub Release in the browser instead of a bundled raw `.md` file.
- **Version.** Bumped from `0.1.0` to `1.0.0-beta.1` (SemVer tag `v1.0.0-beta.1`).
- **Repository hygiene.** Removed template SVGs and trademark-sensitive development fixture references, excluded Fox from production builds, untracked local `Docs/handoff/` session notes, and added `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`, and `.github/` templates.

### Manual QA checklist (from alpha notes)
1. Launch Aside on a fresh profile and step through or skip onboarding. From the tray, choose Make an appearance. Scout visits, and Send them on their way dismisses it.
2. In Settings, import a folder that is not a valid Character Package. Aside explains the problem and the tray stays responsive.
3. Import a valid Character Package folder such as `src-tauri/tests/fixtures/pebble`. That Character becomes selected.
4. Set Work to 1 minute, save, and start Work. When the minute ends, a visit plays for that finished interval.
5. Leave random appearances on. Outside Work, a random visit can arrive; sending it away leaves Aside quiet.
6. Export the diagnostic log and confirm it records that Aside started.
