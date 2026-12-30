---
status: accepted
date: 2026-09-07
---

# Import installs a validated managed Character Package

Windows folder Import validates a strict, data-only Character Package with a reusable Rust validator, stages it, and installs an independent copy at `<app-data>/characters/<id>/`. Package folders are inventory truth; `character-state.json` stores only selection and disabled IDs. The source path is not retained. Imported assets are readable by the Appearance WebView only through Tauri's asset protocol scoped to the managed characters directory.

Import rejects duplicate IDs, including disabled and built-in IDs. Reload is the explicit same-ID replacement path and preserves the installed Package unless staged validation and replacement succeed. Remove deletes only Aside's copy. Reload or Remove targeting an active Character waits for the Appearance to return to Idle.

This keeps Package handling local, deterministic, recoverable, and reusable by a future validation CLI without adding Package code, a plugin runtime, a database, retained source-folder permissions, or a custom file-serving protocol.

## Rejected

- Loading directly from the user's source folder: source availability and permissions would become runtime dependencies.
- A catalog as Package inventory: JSON metadata and installed folders could drift.
- Replacing on duplicate Import: accidental updates would bypass explicit Reload diagnostics and confirmation.
- Passing GLB bytes through IPC or implementing a custom URI protocol: Tauri's scoped asset protocol already supplies the required boundary.
- A separate TypeScript or CLI validator: multiple definitions of a valid Package would drift.

## Consequences

- Format `0` gains a required Package `version`, optional `author` and `description`, strict unknown-field rejection, and the limits later consolidated into `Docs/CHARACTER_PACKAGE_FORMAT.md`.
- Settings owns Import, selection, Enable/Disable, Reload, Remove, diagnostics, and Show in Explorer.
- Scout is the Built-in fallback (ADR-016). A valid imported Character can become the single Selected Character used by tray, Pomodoro, and random Appearances.
- Capability behaviors, Character-creation UI, the CLI executable, AI-harness skills, voice, SFX, and marketplace concerns remain later work.
