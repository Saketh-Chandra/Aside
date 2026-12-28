# Aside handoff — Design language & app-wide UI/UX grill

## Next-session objective

Run a `grill-with-docs` session to define Aside's **design language** and plan **Settings + whole-app UI/UX improvements** *before* starting [ADR 0022 — First-run onboarding](../adr/0022-first-run-onboarding.md).

Do not write product code until the grill settles the design decisions (tokens, theme strategy, primitives, layout/IA, overlay bubble, tray/CLI polish, and scope).

Current repo state at handoff: commit `7f6e767` (`Add CLI & skills setup tab, catalog edit/remove, and ADR 0023-0025 fixes`).

- `cargo test`: **192 passed, 0 failed** (last run prior to commit `7f6e767`)
- `bun test`: **84 passed, 0 failed**
- `bun run build`: **passed**

## Why before ADR 0022 onboarding

Onboarding ([ADR 0022](../adr/0022-first-run-onboarding.md)) will reuse `CliSetupSection`, `SkillSection`, and existing Settings patterns. Settling the design language, component primitives, and visual hierarchy first avoids designing onboarding twice.

## Current UI/UX baseline (facts from the repo)

Inspect these files directly during the grill instead of re-deriving them:

### Styling & design tokens
- `components.json`: shadcn `base-maia` style (`@base-ui/react`), Tailwind v4, `baseColor: "neutral"`, `cssVariables: true`, `iconLibrary: "hugeicons"`.
- `src/App.css`: loads `Figtree Variable` (`@fontsource-variable/figtree`), defines neutral monochrome `:root` and `.dark` OKLCH tokens (`--background`, `--primary`, `--muted`, `--destructive`, `--radius: 0.625rem`, `--sidebar-*`). No brand accent color, no spacing/elevation/motion tokens, and no theme toggle or `prefers-color-scheme` hook activating `.dark`.
- `src/settings.css`: overrides `html, body, #root` to `overflow: hidden; background: var(--background); color: var(--foreground)`.
- `src/components/ui/button.tsx`: the **only** shadcn/Base UI component installed right now.
- `package.json`: `@hugeicons/react` and `@hugeicons/core-free-icons` are installed, but unused anywhere in `src/`.

### App surfaces to cover
1. **Settings window** (`src-tauri/src/lib.rs:983-986`):
   - Fixed `720 x 760` (`resizable(false)`).
   - 4 sidebar tabs in `src/settings/SettingsApp.tsx`: `Settings`, `Reminders`, `Recent visits`, `CLI & skills` (fixed `w-40` sidebar, bottom Save bar shown only on `settings` and `reminders`).
   - `Settings` tab is overloaded: `CharactersSection.tsx` (370 lines) + `AuthorCharacter.tsx` (416 lines), `LineCatalogSection.tsx` (197 lines), Pomodoro durations, Snooze, Random appearances, and Diagnostics/Alpha notes all live in one scrolling column (`SettingsApp.tsx`, 650 lines).
   - Remaining tabs: `PersonalRemindersSection.tsx` (338 lines), Recent visits list (inline in `SettingsApp.tsx`), `CliSetupSection.tsx` (77 lines), and `SkillSection.tsx` (92 lines).
   - Uses mostly native/unstyled form elements (`<input>`, `<input type="checkbox">`, `<select>`, `<textarea>`) instead of shared UI primitives.
   - `CliSetupSection.tsx` and `SkillSection.tsx` were just added and moved to `CLI & skills` in `7f6e767` (not yet visually reviewed in the live app).
2. **Stage overlay & dialogue bubble** (`src/App.tsx:22-26`, `src/three/AppearanceRenderer.ts`):
   - Dialogue bubble uses hardcoded classes (`rounded-2xl border border-white/15 bg-neutral-950/80 text-white shadow-2xl backdrop-blur`), decoupled from CSS tokens and character/theme personality.
   - Personal reminders use a two-step speak sequence (opener + text; optional `(due H:MM AM)` suffix up to ~94 chars tested visually on Windows 11).
   - Check whether the Stage needs any visual polish (bubble tail/anchor, typography, enter/exit motion, reduced-motion support, contrast over light/dark desktops).
3. **Tray menu / window chrome & feedback** (`src-tauri/src/lib.rs` / `src/settings/SettingsApp.tsx`):
   - Check titlebar/window feel on Windows 11 & macOS, resizability (`720 x 760` fixed today), scroll ergonomics, empty states, loading states, error/notice banners, and microcopy consistency.
4. **Future onboarding compatibility** ([ADR 0022](../adr/0022-first-run-onboarding.md)):
   - Confirm how the new design system supports a calm first-run flow reusing `CliSetupSection` and `SkillSection`.

## Grilling agenda for the next session

Topics to settle (one decision at a time) before implementation:

1. **Brand personality & tone** — What should Aside feel like (calm companion, playful desk pet, utilitarian macOS/Windows tool, editorial minimal)? How does tone stay consistent across Settings, overlay dialogue bubble, microcopy, and future onboarding?
2. **Color, typography & theme** — Keep neutral monochrome or introduce a restrained accent? Support Light / Dark / System? Stick with `Figtree Variable` or adjust scale/weights? Define semantic tokens (surface tiers, status colors for `Presented`/`Dropped`/`Merged`/`Replaced`/`Missed`/`Silenced`, focus ring, radius scale).
3. **Component library & iconography** — Adopt more `@base-ui/react` / shadcn primitives (Input, Field, Label, Select, Switch/Checkbox, Card, Badge, Tabs, Alert/Toast, Dialog, Separator, Empty state) and actually use `@hugeicons/react` in nav/status/actions? What replaces native checkboxes/selects/alerts?
4. **Settings window & Information Architecture (IA)** — Should Settings become resizable (with sensible min bounds)? How should the crowded `Settings` tab be split (e.g., `General` / `Focus & schedules` / `Characters` / `Line catalog` / `Reminders` / `Recent visits` / `CLI & skills` / `About & diagnostics`)? Bottom sticky Save bar vs per-section / instant auto-save?
5. **Key screen redesigns & UX pain points** — Characters list + `AuthorCharacter` flow, `LineCatalogSection` (built-in read-only preview vs user-added Edit/Remove), `PersonalRemindersSection` validation/scheduling UX, `Recent visits` scanability/filtering/outcome badges, and `CLI & skills` clarity.
6. **Stage overlay bubble** — Visual pairing with the 3D Character (light/dark adaptability over any wallpaper, max width, two-beat transition timing, `prefers-reduced-motion`, optional subtle speaker framing).
7. **Accessibility & motion** — Keyboard navigation, focus rings, ARIA labels/live regions, contrast ratios, reduced motion.
8. **Deliverable & rollout order** — Produce a concise design-system doc (e.g., `Docs/DESIGN_LANGUAGE.md` or ADR) + phased implementation plan (tokens/primitives → shell/IA → per-section polish → overlay bubble → visual verification), then unblock ADR 0022 onboarding.

## Open items carried forward (do not forget)

- [2026-12-28_01-48_macos-platform-checks.md](2026-12-28_01-48_macos-platform-checks.md): deferred until a real Mac is available. **Stale note:** it still says the macOS `/usr/local/bin/aside` Settings setup and **Install skill** UI are unimplemented — commit `7f6e767` implemented both in code, so they only need real-Mac verification.
- Windows 11 visual verification still pending for: **Reminders** list/form/inline error, **Recent visits** page, **Line catalog** Edit/Remove, and the new **CLI & skills** tab (can be rolled into the post-redesign visual pass).
- Unsigned NSIS release smoke test (`bun run tauri build` + `.cursor/agents/command-eval.md`) is still pending.
- [ADR 0021 — Scene Studio](../adr/0021-scene-studio.md): stays deferred.

## Suggested skills

- `grill-with-docs` — primary skill for the next session (interviews the user and captures decisions into project docs/ADRs).
- `domain-modeling` — if the IA rename/reorganization changes shared domain terms in `CONTEXT.md` (e.g., Triggers, Reminders, Line catalog, Appearance, Stage).
- `blast-radius` — before refactoring shared Settings components or changing window sizing/navigation across Tauri + React.
- `unslop` — when polishing microcopy, helper text, and design-system docs so they read crisply without filler.
