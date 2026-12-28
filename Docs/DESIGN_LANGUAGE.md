# Aside Design Language

Status: decided (pre-implementation)  
Reference inspiration: T3 Code (obsidian-neutral chrome & frameless titlebar) + `t3plus` (`dither-code` — Bayer dithering, selective glass, grouped auto-save cards, live preview, terse copy, strong a11y fallbacks).  
Brand alignment: follows [ASIDE_BRAND_CONTEXT.md](ASIDE_BRAND_CONTEXT.md) for product vocabulary (`appearance`, `visit`, `moment`, `character`, `nudge` — avoid `notification`, `popup`, `daemon`, `overlay event` in UI copy).

---

## 1. Visual personality & principles

- **Clean obsidian-neutral shell, selective tactile accents.** Content surfaces stay calm, flat, and monochrome with `1px` hairline borders. Ordered Bayer dithering and frosted glass appear **only** on high-signal floating/hero moments: the Stage dialogue bubble, the live Settings preview, and subtle status accents.
- **Crisp, honest motion.** No gratuitous animations or tweening. State changes use quick standard transitions (`150ms cubic-bezier(0.4, 0, 0.2, 1)`); floating/resize geometry snaps immediately so UI never lags behind layout; character/bubble entrance uses stepped or subtle fade/rise disabled under `prefers-reduced-motion`.
- **Developer-tool density with human warmth.** Tight spacing, `tabular-nums` on every counter/duration/timestamp, truncated single-line labels with overflow tooltips where needed, and plain second-person microcopy with no exclamation points.
- **Accessible by default.** Decorative layers are `pointer-events: none` and hidden from forced-colors mode; glass degrades gracefully when blur is unavailable or reduced transparency is requested; contrast and keyboard focus rings are explicit.

Anti-patterns to avoid:
- Drop-shadow clutter over stacked cards (use surface steps + `1px` hairline borders).
- Mixing native unstyled checkboxes/selects/alerts with `@base-ui/react` primitives.
- Blocking modals for non-destructive status notices (use inline `role="status" aria-live="polite"` messages).
- Technical jargon in user-facing copy.

---

## 2. Color, theme & tokens

### Theme strategy
- **Modes:** `System` (default), `Light`, `Dark` — user-selectable in `General`.
- **Application:** Sync the `.dark` class on `<html>` from the resolved theme (listening to `prefers-color-scheme` when set to `System`), and persist the preference. Keep the Stage overlay and Settings window synchronized to the same resolved theme.

### Color system (OKLCH, in [src/App.css](../src/App.css))
- Keep the existing neutral monochrome `:root` and `.dark` foundation (`--background`, `--foreground`, `--card`, `--popover`, `--muted`, `--muted-foreground`, `--border`, `--input`, `--sidebar-*`).
- Add **one restrained cool-blue brand accent** (`#6d7cff`-range in OKLCH):
  - `--brand`: e.g. `oklch(0.64 0.19 270)` (tune contrast for both Light & Dark)
  - `--brand-foreground`: high-contrast text/icon color over `--brand`
  - `--brand-soft`: `color-mix(in oklab, var(--brand) 14%, transparent)` for subtle focus/active tints and dither highlights
  - `--ring`: align focus ring to `--brand` or high-contrast neutral (verify ≥ 3:1 against adjacent surfaces)
- Add **semantic status tokens** (color + shape/label, never color alone) for visit outcomes and validation:
  - `Presented` → `--status-success` (muted emerald)
  - `Missed` / `Silenced` → `--status-neutral` (muted foreground)
  - `Merged` / `Replaced` → `--status-info` (`--brand`)
  - `Dropped` → `--status-warning` (amber `#d97706` / `#f59e0b` range)
  - Error / destructive → `--destructive` (existing token)
- Add **elevation / glass tokens** (used selectively on the Stage bubble and live preview):
  - `--glass-opacity`: `52%` (raised to `94%` under `@supports not (backdrop-filter: blur(1px))` and `96%` under `@media (prefers-reduced-transparency: reduce)`)
  - `--glass-blur`: `18px`
  - `--glass-saturate`: `1.35`
  - `--dither-tile`: small ordered Bayer pattern SVG/data-URL background token

### Accessibility overrides
- `@media (prefers-contrast: more)`: replace translucent fills with high-opacity solid surfaces (`≥ 88%`) and stronger borders.
- `@media (forced-colors: active)`: hide decorative dither layers; use `Canvas`, `CanvasText`, and `Highlight`.
- `@media (prefers-reduced-transparency: reduce)`: raise `--glass-opacity` to `96%`.
- `@media (prefers-reduced-motion: reduce)`: disable enter/exit motion and stepped sprite animations.

---

## 3. Typography & iconography

### Font family
- Keep **`Figtree Variable`** (`@fontsource-variable/figtree`), already bundled in [package.json](../package.json).
- Monospace (`ui-monospace, SFMono-Regular, Menlo, monospace`) only for CLI commands, paths, and copyable snippets.

### Type scale
| Role | Size | Weight | Line height | Notes |
| --- | --- | --- | --- | --- |
| Page title | `1.125rem` (18px) | `600` | `1.5rem` | One per Settings tab |
| Section / card group title | `0.8125rem` (13px) | `600` | `1.25rem` | Quiet uppercase/sentence case; prefer sentence case |
| Row title / body | `0.875rem` (14px) | `500` | `1.25rem` | Primary label in settings rows |
| Row description / secondary | `0.8125rem` (13px) | `400` | `1.2rem` | `--muted-foreground` |
| Nav item / pill tab | `0.75rem` (12px) | `500` | `1rem` | Truncate with ellipsis |
| Section eyebrow / metadata | `0.6875rem` (11px) | `500` | `1rem` | `--muted-foreground` |
| Counts, timers, durations, timestamps | inherit | inherit | inherit | Always `font-variant-numeric: tabular-nums` |

### Iconography
- Wire up the already-installed **`@hugeicons/react`** + **`@hugeicons/core-free-icons`** (`components.json` already sets `"iconLibrary": "hugeicons"`).
- Default sizes: `14px`–`16px` (`size-3.5` / `size-4`) in sidebar nav, inline actions, and row headers; `12px` inside compact badges.
- Uniform stroke weight (`1.75`–`2`). Keep icons purposeful (nav, status glyphs, chevrons, copy/edit/delete) — omit decorative icons on plain text rows.

---

## 4. Spacing, radius & borders

- **Radius:** Keep `--radius: 0.625rem` base, deriving nested control radii downward (`calc(var(--control-radius) - 0.125rem)`) so nested pills/segments sit concentrically inside containers. Status dots and compact filter pills use `999px`.
- **Borders:** `1px solid var(--border)` hairlines around grouped cards, inputs, and sidebar divider. Dashed `1px` border only for empty/placeholder drop zones or inactive preview frames.
- **Focus rings:** `2px solid var(--ring)` with `-2px` inset (rows/segments) or `2px` offset (buttons/inputs), always `:focus-visible`.
- **Layout containment:** Apply `contain: layout style` on dense repeating lists (Recent visits, Line catalog, Characters grid) to keep scrolling snappy.

---

## 5. Window chrome & frameless titlebar

### Settings window dimensions ([src-tauri/src/lib.rs](../src-tauri/src/lib.rs))
- **Resizable:** `resizable(true)`, `maximizable(true)`.
- **Default size:** `860 × 680` (up from fixed `720 × 760`).
- **Minimum size:** `680 × 540`.
- Keep single-instance reveal/hide lifecycle (`skip_taskbar` when hidden in tray).

### Custom frameless/overlay titlebar (modeled on T3 Code)
- **macOS:** Use Tauri v2 overlay titlebar (`TitleBarStyle::Overlay` + `hidden_title(true)`) so native traffic lights remain real OS controls aligned with the sidebar top bar (`height: 40px`).
  - Expose a `--window-controls-left` inset CSS variable (≈ `76px`–`88px`, adjusted for zoom) in the sidebar header so nav content never overlaps traffic lights.
  - Collapse the inset when the window enters native fullscreen.
  - Mark topbar empty space with `data-tauri-drag-region`; interactive children stay clickable.
- **Windows:** Use `decorations(false)` with a `36px`–`40px` unified top header strip blending into the sidebar/content background.
  - Render theme-synced Minimize, Maximize/Restore, and Close buttons on the top-right (matching OS caption hit targets and hover affordances — destructive red hover on Close).
  - Mark the header strip `data-tauri-drag-region` while excluding buttons, inputs, tabs, and links.
  - Keep a subtle `1px` outer border when unmaximized so window edges stay distinct over matching dark/light desktops.
  - Confirm drag, resize handles, and Snap/maximize behavior visually on Windows 11.

> **Platform verification note:** macOS overlay titlebar inset and fullscreen behavior require real-Mac verification (track alongside the deferred items in [2026-12-28_01-48_macos-platform-checks.md](handoff/2026-12-28_01-48_macos-platform-checks.md)).

---

## 6. Information Architecture & Settings shell

### Split the sidebar into 7 focused tabs
Replaces the overloaded 4-tab layout in [SettingsApp.tsx](../src/settings/SettingsApp.tsx):

1. **General** — Theme (`System` / `Light` / `Dark`), **live miniature Stage & bubble preview** (with subtle dither backdrop), quick "Make an appearance" test trigger, and collapsible **Advanced** `<details>` (Diagnostics log export, Alpha notes, About/version, future "Reopen onboarding" entry).
2. **Focus & schedules** — Pomodoro durations (Work / Break), Snooze, Random appearances (active hours, interval, daily cap, cooldown), Water & Take-a-break nudges, Away threshold. Rarely tuned knobs live inside a collapsible **Advanced** `<details>` group.
3. **Characters** — Character inventory cards with live/thumbnail previews + Author/import flow ([CharactersSection.tsx](../src/settings/CharactersSection.tsx), [AuthorCharacter.tsx](../src/settings/AuthorCharacter.tsx)).
4. **Line catalog** — Built-in read-only lines clearly separated from user-added lines with Edit/Remove ([LineCatalogSection.tsx](../src/settings/LineCatalogSection.tsx)).
5. **Reminders** — Personal reminders list, inline validation, and create/edit form ([PersonalRemindersSection.tsx](../src/settings/PersonalRemindersSection.tsx)).
6. **Recent visits** — Compact scannable log with **outcome filter pill bar** (`All`, `Presented`, `Missed`, `Dropped`, `Merged`, `Silenced`, `Replaced`), semantic outcome dots/badges, and `tabular-nums` timestamps.
7. **CLI & skills** — `aside` command setup ([CliSetupSection.tsx](../src/settings/CliSetupSection.tsx)) and harness skill install ([SkillSection.tsx](../src/settings/SkillSection.tsx)).

### Sidebar dimensions & chrome
- Fixed compact width (`w-48` / `192px`, collapsible only if needed later) matching `--sidebar` background with a `1px` right hairline divider.
- Active tab uses `--sidebar-accent` pill fill + crisp icon + `--sidebar-foreground` text (subtle inset `1px` border in Light mode for definition, matching `t3plus`).

### Save model
- **Instant auto-save per control** for scalar/toggle settings (`General`, `Focus & schedules`, `Theme`).
  - Debounce numeric text inputs lightly (e.g., `300ms` or commit on blur/`Enter`) so invalid mid-keystroke values don't persist.
  - Show inline per-card status via `role="status" aria-live="polite"` (`Saved`, or clear inline error preserving the draft) — **no sticky bottom Save bar**.
- **Explicit Save/Create/Cancel** only for multi-field item forms (`Reminders`, `Line catalog`, `AuthorCharacter`).

---

## 7. Shared UI primitives (`@base-ui/react` / shadcn)

Expand beyond [src/components/ui/button.tsx](../src/components/ui/button.tsx) using the repo's `base-maia` shadcn setup ([components.json](../components.json)):

- **Core inputs:** `Input`, `Textarea`, `Select`, `Switch`, `Checkbox`, `Label`, `Field` (title + description + inline error).
- **Layout & grouping:** `Card` / custom `SettingsCard` & `SettingsRow` (`title` + `description` + `control`, optional `extra` preview/disclosure slot, modeled directly on `t3plus`'s `row()`), `Separator`, native `<details>` styled as `AdvancedDisclosure`.
- **Feedback & status:** `Badge` (semantic outcome variants + `tabular-nums`), `Alert` (inline error/notice banner), `EmptyState` (icon + concise instructional copy), `ConfirmDialog` (`Dialog` for destructive actions like removing a line or character — no native `confirm()`/`alert()`).
- **Navigation & controls:** `SegmentedControl` (pill radiogroup for Theme switcher and Recent visits outcome filter), `Tooltip` (for truncated labels and icon buttons).

---

## 8. Key screen flourishes (from `t3plus`)

1. **Live miniature Stage & bubble preview** (in `General`, optionally reused in `Characters`):
   - Shows the active theme, restrained Bayer-dither glow backdrop, glass dialogue bubble, and sample companion line — updates immediately when toggling Theme or picking a Character.
2. **Recent visits outcome filter pills + semantic badges:**
   - Single-row segmented pill bar (`All` + outcomes with counts in `tabular-nums`).
   - Each visit row shows outcome dot + badge, trigger kind, brief context/reason, and right-aligned `tabular-nums` timestamp.
3. **Collapsible `<details>` Advanced disclosures:**
   - Keeps primary views airy by tucking infrequent tuning (cooldown, away threshold, diagnostics export, alpha notes) behind clean rotating-chevron disclosures (`150ms cubic-bezier(0.4, 0, 0.2, 1)`).

---

## 9. Stage overlay dialogue bubble ([src/App.tsx](../src/App.tsx))

- Replace hardcoded `bg-neutral-950/80 text-white border-white/15` with theme-adaptive frosted glass tokens:
  - Light mode: frosted white/neutral glass with dark ink, hairline dark-alpha border.
  - Dark mode: obsidian glass with white ink, hairline white-alpha border.
  - Uses `--glass-opacity`, `--glass-blur`, `--glass-saturate`, plus a subtle Bayer-dither accent edge or tiny status dot tinted with `--brand`.
- Keep generous legibility over arbitrary wallpapers (ensure strong inner contrast, fall back to `94%`–`96%` opacity under no-blur / reduced-transparency / high-contrast media queries).
- Max width constrained cleanly for ~94-character reminder lines (two-beat sequence: opener → reminder text with optional `(due H:MM AM)` suffix).
- Enter/exit: crisp subtle stepped fade/rise (≤ `150ms`); completely disabled under `prefers-reduced-motion: reduce`.
- Maintain `sr-only` `aria-live="polite"` status region for screen readers.

---

## 10. Microcopy & tone

Match [ASIDE_BRAND_CONTEXT.md](ASIDE_BRAND_CONTEXT.md) + `t3plus`'s concise developer-tool voice:
- Terse, second-person, sentence case, no exclamation points.
- Examples:
  - Title/subtitle: *"Focus & schedules — Set when characters step in during your workday."*
  - Empty state (Recent visits): *"No visits yet. Trigger Make an appearance from General or the tray to see one here."*
  - Inline save status: *"Saved"* / *"Enter a number between 1 and 180."*
  - CLI setup: *"Link the aside command onto your PATH so scripts and agents can reach Aside."*

---

## 11. Compatibility with ADR 0022 (First-run onboarding)

[ADR 0022](adr/0022-first-run-onboarding.md) will reuse:
- The same frameless/overlay titlebar shell and resizable card container.
- Theme-synced `SettingsCard` / `SettingsRow` primitives, `SegmentedControl`, and `Button` variants.
- `CliSetupSection` and `SkillSection` directly without duplicating layout or styling.
- The live miniature Stage preview to introduce the companion warmly on first launch.
- A "Reopen onboarding" entry tucked inside `General → Advanced`.

---

## 12. Phased implementation plan

Do not start product edits until Phase 1 begins intentionally. Execute in order, verifying build/tests after each phase:

1. **Phase 1 — Tokens, theme engine & UI primitives**
   - Update [src/App.css](../src/App.css) with `--brand`, semantic status tokens, glass/dither tokens, and a11y media queries (`prefers-contrast`, `forced-colors`, `prefers-reduced-transparency`, `prefers-reduced-motion`).
   - Add theme state (`System` / `Light` / `Dark`) + `.dark` sync shared across Settings and Stage.
   - Add shadcn/`@base-ui/react` primitives (`input`, `textarea`, `select`, `switch`, `checkbox`, `label`, `card`, `badge`, `separator`, `dialog`, `alert`, `tooltip`) plus `SettingsCard`, `SettingsRow`, `SegmentedControl`, `AdvancedDisclosure`, and `EmptyState`.
   - Wire up `@hugeicons/react`.
2. **Phase 2 — Frameless Settings window & 7-tab IA shell**
   - Update [src-tauri/src/lib.rs](../src-tauri/src/lib.rs) (`create_settings_window`) to `860 × 680`, `min 680 × 540`, resizable/maximizable, platform overlay/frameless config.
   - Build custom draggable titlebar header (macOS inset-aware, Windows caption buttons).
   - Split [src/settings/SettingsApp.tsx](../src/settings/SettingsApp.tsx) into the 7 sidebar tabs with instant auto-save + inline `aria-live` status (remove sticky bottom Save bar).
3. **Phase 3 — Per-section redesign & `t3plus` flourishes**
   - `General`: theme switcher, live miniature Stage/bubble preview, "Make an appearance" button, collapsible Diagnostics/Alpha/About `<details>`.
   - `Focus & schedules`: grouped cards, debounced/blur numeric auto-save, Advanced `<details>`.
   - `Characters` & `AuthorCharacter`: unified primitives, clean card hierarchy, `ConfirmDialog` for destructive actions.
   - `Line catalog`: clear built-in vs. user-added split, inline Edit/Remove with `ConfirmDialog`.
   - `Reminders`: unified form primitives, inline validation, clean list scanability.
   - `Recent visits`: outcome filter pill bar with `tabular-nums` counts, semantic outcome dots/badges, `EmptyState`.
   - `CLI & skills`: polish `CliSetupSection` and `SkillSection` onto `SettingsCard` / `SettingsRow`.
4. **Phase 4 — Stage overlay dialogue bubble**
   - Migrate [src/App.tsx](../src/App.tsx) bubble from hardcoded dark classes to theme-adaptive glass + subtle dither accent + reduced-motion-safe entrance.
5. **Phase 5 — Visual verification & ADR 0022 unblock**
   - Windows 11 live visual check covering all 7 tabs, Light/Dark modes, frameless drag/resize/caption buttons, Reminders, Recent visits filtering, Line catalog Edit/Remove, CLI & skills, and Stage bubble contrast over light & dark wallpapers.
   - Run `cargo test`, `bun test`, `bun run build`.
   - Keep macOS overlay titlebar/inset checks tracked in [2026-12-28_01-48_macos-platform-checks.md](handoff/2026-12-28_01-48_macos-platform-checks.md).
   - Begin [ADR 0022 — First-run onboarding](adr/0022-first-run-onboarding.md).
