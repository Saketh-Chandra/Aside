# Aside handoff — Remaining UI/UX review & polish

## Next-session objective

Review screenshots and polish the remaining uninspected Aside UI/UX screens (Settings tabs, the 5-step onboarding window, and Stage overlay bubble contrast), then run the remaining Windows 11 QA walkthrough items.

## Repo state at handoff

- **PR #4** (`feat/onboarding-and-settings-polish` → `dev`) is merged on `origin/dev`:
  - `origin/dev`: `b55f092` (`Merge pull request #4 from Saketh-Chandra/feat/onboarding-and-settings-polish`)
  - Feature commit: `4c6c87e` (`Implement first-run onboarding (ADR 0022) and polish Settings UI/UX`)
- Local working tree is clean, still checked out on `feat/onboarding-and-settings-polish` (`4c6c87e`); local `dev` is behind at `fb7e5a4`.
- **First step next session:** sync local `dev` (`git checkout dev; git pull`) and branch from it before making edits (e.g., `feat/ui-ux-polish-pass`).
- Last verification before commit `4c6c87e`:
  - `cargo test --manifest-path src-tauri/Cargo.toml`: **196 passed, 0 failed**
  - `bun run check` (`tsc --noEmit`): **passed**
  - `bun test`: **87 passed, 0 failed**
  - `bun run build`: **passed** (`dist/onboarding.html` emitted alongside `index.html` and `settings.html`)

## Already completed in PR #4 (do not redo)

- **ADR 0022 first-run onboarding implemented:** [0022-first-run-onboarding.md](../adr/0022-first-run-onboarding.md) (`status: accepted`), [ALPHA.md](../ALPHA.md), `settings.json` schema v5 (`onboardingCompletedAt`, `onboardingVersion`), `--no-onboarding` headless CLI launch flag, standalone `onboarding` window with `async fn` `spawn_blocking` commands (fixes Windows WebView2 sync-command deadlock), automatic-visit gating, close (`X`) marking complete, `settings://changed` cross-window sync, and **Reopen onboarding** under `General → Advanced & diagnostics`.
- **UI/UX screenshot reviews & polish already shipped** (see commit `4c6c87e` for exact diffs):
  - `General` & `StagePreview` (`src/App.css`, `src/components/ui/settings-primitives.tsx`, `src/settings/CharacterAvatar.tsx`, `src/settings/StagePreview.tsx`, `src/settings/SettingsApp.tsx`) — frameless avatar over dither floor, `Make an appearance` moved to `outline` `xs` in preview header, lifted dark-mode surfaces/borders, sharper `SegmentedControl`, capitalized speaker name, single accent dot, more top padding.
  - `Reminders` (`src/settings/PersonalRemindersSection.tsx`, `src/settings/SettingsApp.tsx`) — compact inline icon actions (`Edit02Icon`, `Delete02Icon`) beside toggle, `Past`/`Off` badges & muted inactive rows, localized one-time dates, inline `· During work` / `· Skips Work`, deduplicated header copy, aligned `+ Add reminder`, footer simplified to `v0.1.0`.
  - `Characters` (`src/settings/CharactersSection.tsx`, `src/settings/CharacterPreview3D.tsx`, `src/settings/characterThumbnails.ts`) — single primary `Make an appearance` button (`Import folder` demoted to `outline`), redundant `• Selected` badge removed inside `On stage`, reserved trailing slot aligning `Select` buttons across cards, `ArrowUpRight01Icon` on `Character Package format`, `Drag to turn` moved inside preview frame, and brighter 3-point + fill lighting (`aside.thumb.v2:` cache bump) for dark characters.
  - `Edit / Add Character` (`src/settings/AuthorCharacter.tsx`) — `items-end sm:grid-cols-[minmax(0,1fr)_13rem]` grid, muted GLB path chip, top-right `Close`, bordered footer with `Save` / `Preview appearance` / `Cancel`, softer `Drag to turn` opacity.
  - Onboarding `Welcome` step (`src/onboarding/OnboardingApp.tsx`) — moved `InlineAlert` banners below step content to prevent layout shift on **Make an appearance**; removed duplicate header `Drag to turn` label.

## Remaining UI/UX items to review & polish

Ask the user for screenshots (or inspect live) for each screen and apply the same design-language bar from [DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md):

1. **Settings → `Focus & schedules`** (`src/settings/SettingsApp.tsx`) — check card density, alignment of numeric/time inputs, `Advanced` disclosure balance, and `Save` status feedback.
2. **Settings → `Line catalog`** (`src/settings/LineCatalogSection.tsx`) — add/edit/remove sentence flow, built-in disclosure, spacing, and row actions (compare against the polished `PersonalRemindersSection` icon-button pattern).
3. **Settings → `Recent visits`** (`src/settings/SettingsApp.tsx`) — outcome filter pills (`SegmentedControl`), status badges, timestamps (`tabular-nums`), and empty state.
4. **Settings → `CLI & skills`** (`src/settings/CliSetupSection.tsx`, `src/settings/SkillSection.tsx`) — status badges, path chip consistency, button hierarchy, and copy/feedback notices.
5. **Onboarding standalone window (all 5 steps)** (`src/onboarding/OnboardingApp.tsx`) — step progress bar wrapping/overflow at min width (`640 × 540`), `Welcome` preview framing, `Character & focus` spacing and input alignment, `CLI & skills` scroll height, `Startup` density, and `Ready` summary card. Check notice/error alert placement after moving them below step content.
6. **Stage overlay bubble contrast** (`src/App.tsx`, `src/App.css`) — verify frosted-glass dialogue bubble legibility over bright light and dark wallpapers, and verify Light vs. Dark theme parity across Settings and Onboarding.
7. **Consistency sweep across tabs** — verify consistent button casing (sentence case), action label naming (`Make an appearance` vs. `Preview appearance`), footer/header alignment, and `focus-visible` / reduced-motion polish.

## Also worth verifying / housekeeping (secondary)

- **Windows 11 fresh-profile onboarding QA:** verify no-`settings.json` auto-open, `Skip setup`, closing with `X`, `Finish` + `Open Settings`, **Reopen onboarding** (no hang), automatic visits held until completion, and `aside appearance` staying headless (`--no-onboarding`).
- **Windows 11 `Launch on startup`:** confirm toggle matches Task Manager → Startup apps.
- **Stale macOS handoff notes:** [2026-12-28_01-48_macos-platform-checks.md](2026-12-28_01-48_macos-platform-checks.md) still states `/usr/local/bin/aside` and **Install skill** UI are unimplemented and omits `TitleBarStyle::Overlay` inset/fullscreen and LaunchAgent plist checks.
- **Unsigned NSIS smoke test:** `bun run tauri build` + `.cursor/agents/command-eval.md` (still pending).
- **[ADR 0021 — Scene Studio](../adr/0021-scene-studio.md):** remains deferred.

## Key references

- [DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md)
- [0022-first-run-onboarding.md](../adr/0022-first-run-onboarding.md)
- [2026-12-28_15-50_adr-0022-onboarding-grill.md](2026-12-28_15-50_adr-0022-onboarding-grill.md)
- [ALPHA.md](../ALPHA.md)
- Commit `4c6c87e` (PR #4 merged as `b55f092`)

## Suggested skills

- `frontend-design` / `ui-ux-pro-max` (if installed) — apply crisp visual hierarchy, alignment, contrast, and spacing polish matching [DESIGN_LANGUAGE.md](../DESIGN_LANGUAGE.md).
- `verify-frontend` (or project check commands `bun run check`, `bun test`, `bun run build`) — run after UI edits to keep types, tests, and multi-page Vite output (`index.html`, `settings.html`, `onboarding.html`) green.
- `handoff` — at the end of the next session if any visual QA or release checks remain.
