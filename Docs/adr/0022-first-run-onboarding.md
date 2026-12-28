---
status: accepted
date: 2026-12-28
---

# First-run onboarding

Aside opens a standalone onboarding window once on a true first launch so people can meet their companion, pick a character and basic focus defaults, set up the `aside` command and harness skill, and choose how Aside starts. Afterward Aside stays quiet in the tray until visited or reopened from Settings.

The public control CLI puts its setup step in Settings (`CliSetupSection` and `SkillSection`): on macOS it links `aside` onto `PATH`, and on both platforms it can install the skill into a harness. Onboarding reuses those components directly instead of replacing them.

## Decisions

### First-launch surface
- On a true first launch (`onboardingCompletedAt` is `null`), Aside opens a **standalone onboarding window** automatically, even though `start_hidden` defaults to `true`.
- It uses the same frameless/overlay titlebar language as Settings (`WindowTitlebar`, `decorations(false)` on Windows/Linux, `TitleBarStyle::Overlay` on macOS) and the shared design tokens and UI primitives.
- Closing the onboarding window with the titlebar close button (**X**) counts as skipping/completing so Aside stays quiet on future launches.
- Reopening onboarding from **Settings → General → Advanced & diagnostics** opens the standalone onboarding window alongside Settings without clearing previously saved choices.

### Scout timing on first launch
- While onboarding has not been completed or skipped, **automatic/scheduled/random visits are held** so Scout does not interrupt setup.
- Explicit user- or CLI-triggered appearances (**Make an appearance** inside onboarding, tray **Make an appearance**, or `aside appearance`) still work immediately.
- Completing, skipping, or closing onboarding releases normal scheduling immediately.

### Step flow (v1)
Five compact, skippable steps with Back / Skip / Next controls and a top-level **Skip setup** action:
1. **Welcome** — live Scout preview (`StagePreview` / `CharacterPreview3D`) and a **Make an appearance** test button.
2. **Character & focus** — picker showing available characters (only Scout on a fresh install, with a quiet note that more can be imported in **Settings → Characters**), plus Work / Break durations, Random Active hours, and Daily cap.
3. **CLI & skills** — reuses `CliSetupSection` (`aside` command PATH setup) and `SkillSection` (Cursor / Claude Code / Codex skill install).
4. **Startup** — `Start hidden` and `Launch on startup` toggles reusing existing `settings.rs` and `autostart.rs` controls.
5. **Ready** — brief summary and **Finish** button (with an optional action to open Settings).

### Skip & reopen UX
- Every step and the entire flow can be skipped cleanly.
- Skipping (or clicking **X**) persists completion just like clicking **Finish**, so Aside stays quiet afterward.
- **Settings → General → Advanced & diagnostics** provides a **Reopen onboarding** action that opens the standalone onboarding window.

### State model & updates
- `settings.json` bumps to **`SETTINGS_SCHEMA_VERSION = 5`** and adds:
  - `onboardingCompletedAt: string | null` (RFC 3339 / UTC ISO timestamp when finished, skipped, closed, or migrated)
  - `onboardingVersion: u32` (`0` before completion, current `ONBOARDING_VERSION = 1` once completed/skipped/migrated)
- Future releases that add a new setup step **never auto-reopen** onboarding; new setup capabilities surface quietly in Settings instead.

### Upgrades & headless CLI launches
- **Existing users** loading a `settings.json` with `schemaVersion < 5` (v1–v4) are migrated as already completed (`onboardingCompletedAt` set to the migration timestamp, `onboardingVersion = ONBOARDING_VERSION`) so upgrades never surprise them with a first-run window.
- **Headless CLI auto-launch** (`control::spawn_app()`) passes `--no-onboarding` so background invocations started by the `aside` CLI never pop the onboarding window. On a brand-new profile with no `settings.json`, the headless launch leaves `onboardingCompletedAt: null` so the user's first normal GUI launch still shows onboarding.

## Non-goals
- Character package importing inside onboarding (lives in **Settings → Characters**).
- Full tuning of every reminder, cooldown, or catalog line (stays in Settings).
- Re-running onboarding automatically when future versions add optional steps.
