# Aside handoff — Implement ADR 0020 only

## Next-session objective

Implement [ADR 0020](../adr/0020-visit-waits-for-whole-plays.md) only. Do not implement the public CLI. Do not grill it in this session. A different session grills that CLI from scratch and writes its ADR: [2026-11-26_21-50_public-cli-grill.md](2026-11-26_21-50_public-cli-grill.md). No public-CLI question has been answered. If that ADR file exists when you read this, leave it unbuilt.

Do not reopen the visit-timing discussion. ADR 0020 is accepted and is the contract. It is not built. Today's scene still uses 1.2s, 2.2s, and 1.0s.

ADR 0020: a visit step waits for a whole number of Plays of its Clip. Talk and entrance default to 1. The idle count is optional. Unset, the idle Clip is only the landing frame. Set, the Character holds that many Plays at the rest spot before the line. The counts belong to the Character in Manifest Format `3`. Format `1` and Format `2` stay valid and mean those defaults. Format `3` keeps Format `2`'s Dialogue lists. Write the Format `3` document when the format is built. The architecture summary is the ADR-020 section of `Docs/architecture/ARCHITECTURE_DECISIONS.md`. Sequencing: `Docs/architecture/README.md`.

The Settings editor and Test Appearance stay as [ADR 0018](../adr/0018-settings-authored-package-and-line-catalog.md). Edit stays on an imported Character only. Saving the same Package ID asks before Aside replaces its copy and keeps Dialogue. Test Appearance plays the form and does not write a Package. The Appearance surface opens after the Settings request returns.

## Implement

1. ADR 0020, including Format `3` and the scene that waits on Plays.

Clean-machine checks stay parked. The Mac artifact is built on a Mac. Do not SSH to remeasure. Do not put the lab password in the repo.

## Uncommitted, do not discard

On `dev`, at `2af60d4` ("Enhance appearance session handling for random deadlines"). That commit is the random-lead rule. Do not reopen it. The user has not asked to commit the tree below.

Modified: `CONTEXT.md`, `Docs/ALPHA.md`, `Docs/CHARACTER_PACKAGE_FORMAT_1.md`, `Docs/adr/0018-settings-authored-package-and-line-catalog.md`, `Docs/architecture/ARCHITECTURE_DECISIONS.md`, `Docs/architecture/README.md`, `Docs/research/2026-11-15_windows-vm-idle-memory.md`, `public/characters/scout/manifest.json`, `src-tauri/src/appearance.rs`, `src-tauri/src/character/glb.rs`, `src-tauri/src/character/mod.rs`, `src-tauri/src/character/validate.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/pomodoro.rs`, `src/appearance/events.test.ts`, `src/appearance/events.ts`, `src/appearance/useAppearanceRuntime.ts`, `src/character/loadPackage.test.ts`, `src/character/loadPackage.ts`, `src/character/manifest.test.ts`, `src/character/manifest.ts`, `src/scene/selectScene.ts`, `src/settings/CharactersSection.tsx`, `src/settings/SettingsApp.tsx`, `src/settings/characters.ts`, `src/settings/ipc.ts`, `src/settings/schema.test.ts`.

Untracked: `Docs/CHARACTER_PACKAGE_FORMAT_2.md`, `Docs/adr/0020-visit-waits-for-whole-plays.md`, `fixtures/`, `src-tauri/src/catalog.rs`, `src-tauri/src/character/author.rs`, `src-tauri/src/character/identity.rs`, `src/scene/lines.test.ts`, `src/scene/lines.ts`, `src/settings/AuthorCharacter.tsx`, `src/settings/LineCatalogSection.tsx`, `src/settings/editDraft.test.ts`, `src/settings/editDraft.ts`, `src/settings/packageId.test.ts`, `src/settings/packageId.ts`.

Ask before committing. `fixtures/pebble` is the small original Character for the import check. Do not use Package IDs `scout`, `fox`, or `spider-man` for a new fixture.

Library tests last passed: `cargo test --lib` from `src-tauri` (118, then a filtered run after the surface-timing change). Frontend typecheck passed (`bun run check`). The Settings window was not clicked through after the freeze fix. Restart Aside before judging Test Appearance.

## Known limit, not a new task

The idle ticker is about once a second, so a cold random visit can still miss. Leave that unless a later run shows the miss again.

## Already settled

- Random-lead rule is `2af60d4`. A deadline already 2 or more seconds old rolls forward and is not a Missed Appearance. One still ahead prepares for the last 2 seconds only when the visit would be allowed. **Make an appearance** starts at its Trigger. `Docs/adr/0019-release-appearance-surface-at-idle.md`.
- ADR 0019's idle release is `b05b5b4`. Placement is `313d5c5`.
- Docs that said ADR 0019 was unbuilt, the first-frame log line, the tray icon behind Show hidden icons, and the 22 November idle sample are in this uncommitted tree. Do not remeasure.
- Visit timing is [ADR 0020](../adr/0020-visit-waits-for-whole-plays.md). Whole Plays, not typed seconds and not a Clip sped up to fit a clock. Every visit, not Test Appearance only. Idle hold only when the author sets a count. Counts live in the Package. `Play` is in `CONTEXT.md`.
- The public CLI has no ADR. A later session grills it fresh and writes that ADR. Do not carry a question over from the visit-timing chat. Nothing about the CLI was chosen there. A debug build listens for `appearance`, `send-away`, `random`, `work-complete`, `break-complete`, plus `import` and `quit`. A release build does not listen. Those visit commands fire a Trigger and do not move the Pomodoro clock. The ADR 0020 session does not build a public listener.

## Suggested skills

- Do not call `grilling` or `grill-with-docs` at the start. Implement ADR 0020 only.
- `domain-modeling` — call it before editing `CONTEXT.md` or an ADR, and only if implementation changes a term or the decision.
- `diagnosing-bugs` — call it before changing runtime code if a visit still cuts a Clip, or if Test Appearance freezes Settings or the Character does not reach the Stage after a restart.
