# Aside handoff — ADR 0022 First-run onboarding (grill & implementation)

## Next-session objective

Discuss and finalize [ADR 0022 — First-run onboarding](../adr/0022-first-run-onboarding.md) (run a short grill if any decisions are still open), update the ADR from `status: proposed` to accepted, and then implement first-run onboarding on top of the new design system.

Do not write product code until the open questions in ADR 0022 are settled.

## Repo state at handoff

- Design-language PR was reported merged to `dev`.
- Remote state observed when writing this handoff:
  - `origin/dev`: `fb7e5a4` (includes the merged design-language work)
  - `origin/feat/design-language`: `6eaaf2c` (`Implement design language, frameless Settings shell, 3D previews, startup controls, and tray polish`)
- Local working tree when writing this handoff: clean, still checked out on `feat/design-language` (`6eaaf2c`); local `dev` is behind at `9574657`.
- First step in the next session: sync local `dev` (`git checkout dev; git pull`) and branch from it once ready to implement.
- Last verification run before commit `6eaaf2c`:
  - `cargo test`: **194 passed, 0 failed**
  - `bun run check` (`tsc --noEmit`): **passed**
  - `bun test`: **86 passed, 0 failed**
  - `bun run build`: **passed**

## Prerequisites now complete (what onboarding can reuse)

The design-language branch delivered everything ADR 0022 was waiting on — reuse these directly instead of duplicating layout or styling:

- **Design spec & tokens:** [DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md), `src/App.css` (`System`/`Light`/`Dark` theme engine via `src/theme/theme.ts`, cool-blue `--brand`, semantic status tokens, masked Bayer-dither glow `.aside-dither-glow`, frosted glass `.aside-glass`, full a11y fallbacks).
- **Window shell & chrome:** `create_settings_window` in `src-tauri/src/lib.rs:993-1013` (`860 × 680`, min `680 × 540`, `resizable(true)`, `TitleBarStyle::Overlay` on macOS, `decorations(false)` on Windows/Linux) + `src/settings/WindowTitlebar.tsx`.
- **Shared primitives:** `src/components/ui/` (`Button`, `Input`, `Textarea`, `Switch`, `Checkbox`, `Select`, `Badge`, `Separator`, `Dialog`/`ConfirmDialog`, `Menu`, `Tooltip`, and `settings-primitives.tsx`: `PageHeader`, `SettingsCard`, `SettingsRow`, `SegmentedControl`, `AdvancedDisclosure`, `EmptyState`, `InlineAlert`).
- **Setup components ADR 0022 explicitly reuses:**
  - `src/settings/CliSetupSection.tsx` (`aside` CLI PATH setup / status badge)
  - `src/settings/SkillSection.tsx` (Cursor / Claude Code / Codex skill install / status badges)
- **Live companion preview:** `src/settings/StagePreview.tsx`, `src/settings/CharacterPreview3D.tsx` (single WebGL context, pauses on `document.hidden`), `src/settings/CharacterAvatar.tsx` (cached low-utilization WebP thumbnails with `DitherAvatar` fallback).
- **Startup behavior already added (`SETTINGS_SCHEMA_VERSION = 4`):**
  - `start_hidden` in `src-tauri/src/settings.rs` defaults to `true`; when `false`, `setup()` calls `open_settings()` (`src-tauri/src/lib.rs:1173,1229-1230`).
  - `src-tauri/src/autostart.rs` reads/writes OS launch-on-startup state (`HKCU\...\Run` on Windows, LaunchAgent plist on macOS) and is exposed in `General → Startup` (`src/settings/SettingsApp.tsx`).
- **Reorganized tray menu:** `src-tauri/src/tray.rs` (7 top-level rows, state-aware `Reset` / `Send them on their way`, debug-only items inside `Debug ▸`).
- **Advanced slot reserved:** `General → Advanced & diagnostics` (`AdvancedDisclosure` at `src/settings/SettingsApp.tsx:633`) is already the designated place for a future **"Reopen onboarding"** entry per [DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md).

## Grilling agenda for ADR 0022

Start directly from the 5 open questions in [ADR 0022](../adr/0022-first-run-onboarding.md), plus the concrete implementation seams introduced by `start_hidden` and `autostart`:

1. **First-launch surface** — Does onboarding open a window automatically on first launch (even though `start_hidden` defaults to `true`), or wait until the user opens Settings? Dedicated modal/overlay inside Settings vs. standalone window?
2. **Scout timing on first launch** — Does Scout still appear right away with no setup (current [ALPHA.md](../ALPHA.md) contract), or wait until onboarding finishes or is skipped? Consider adding a live preview (`StagePreview` / `CharacterPreview3D`) or a "Meet Scout" / `Make an appearance` beat inside onboarding.
3. **Included steps & order** — Confirm which steps belong in v1 vs. stay in Settings:
   - Welcome + companion preview (and quick `Make an appearance` test)
   - Startup preference (`Start hidden` & `Launch on startup` — decide whether defaults should be confirmed here)
   - `aside` CLI command setup (`CliSetupSection`)
   - Harness skill install (`SkillSection`)
   - Optional quick tuning: Character picker, Pomodoro lengths, Active hours, Daily cap (keep minimal or link to `Focus & schedules`?)
4. **Skip & reopen UX** — Can every step (and the whole flow) be skipped cleanly? Confirm reopening via `General → Advanced & diagnostics` and whether skipping persists as completed so Aside stays quiet afterward.
5. **State model & updates** — Where should onboarding state live (e.g., `settings.json` schema v5 bump with `onboarding_completed_at` / `onboarding_version`, or a small flag file)? Does a future release that adds a new setup step re-show onboarding (only for the new step vs. never automatically)?
6. **Interaction with `aside` CLI & existing users** — Existing users who already have `settings.json` (v1–v4) or users launching via the `aside` CLI (auto-launch): make sure upgrading or headless CLI runs don't unexpectedly pop an onboarding window.
7. **Alpha / docs impact** — Update [ALPHA.md](../ALPHA.md) if first-launch behavior changes (it currently states *"The window stays hidden until a visit"* and *"Scout visits with no setup"*).

## Suggested implementation outline (after grill settles)

1. Update `Docs/adr/0022-first-run-onboarding.md` (status → `accepted`, record all settled decisions and non-goals).
2. Add persisted onboarding state (likely in `src-tauri/src/settings.rs` with backward-compatible migration + tests, respecting headless CLI launch if applicable).
3. Decide launch trigger in `src-tauri/src/lib.rs` (distinguish true first run vs. existing config vs. `start_hidden`).
4. Build the onboarding view reusing `WindowTitlebar`, `SettingsCard`/`SettingsRow`, `StagePreview`/`CharacterPreview3D`, `CliSetupSection`, `SkillSection`, and existing `autostart` / `startHidden` controls.
5. Wire **"Reopen onboarding"** into `General → Advanced & diagnostics` in `src/settings/SettingsApp.tsx`.
6. Update `Docs/ALPHA.md` (if first-launch copy changes) and verify with `cargo test`, `bun run check`, `bun test`, `bun run build`, plus a fresh-profile Windows 11 walkthrough.

## Open items carried forward (do not forget)

- **Windows 11 visual checks still worth doing** (can be bundled with onboarding QA):
  - Uninspected tabs from the design-language rollout: `Line catalog` (add/edit/remove + built-in disclosure), `Reminders`, `Recent visits` (outcome filter pills + badges + empty state), `CLI & skills`, and Stage overlay bubble contrast over light/dark wallpapers.
  - `Launch on startup` toggle verified against Task Manager → Startup apps.
- **macOS checks (deferred until a real Mac is available):** tracked in [2026-12-28_01-48_macos-platform-checks.md](2026-12-28_01-48_macos-platform-checks.md). **Stale notes in that file:**
  - `/usr/local/bin/aside` Settings setup and **Install skill** UI are now implemented (`7f6e767` / `6eaaf2c`) and only need real-Mac verification.
  - Also add real-Mac checks for the overlay titlebar left inset/fullscreen behavior (`TitleBarStyle::Overlay`) and the new LaunchAgent plist (`src-tauri/src/autostart.rs`).
- **Unsigned NSIS release smoke test:** `bun run tauri build` + `.cursor/agents/command-eval.md` still pending.
- **[ADR 0021 — Scene Studio](../adr/0021-scene-studio.md):** stays deferred.

## Suggested skills

- `grill-with-docs` — interview through the open ADR 0022 questions and record settled decisions directly into `Docs/adr/0022-first-run-onboarding.md`.
- `domain-modeling` — if onboarding introduces new persisted terms or state transitions (e.g., first-run vs. upgraded user, setup step versions).
- `blast-radius` — before changing `src-tauri/src/lib.rs` startup routing, `settings.json` schema version, or `start_hidden` / CLI auto-launch behavior.
