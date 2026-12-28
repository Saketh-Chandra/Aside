# Character Package format 0

Status: superseded by [Format 1](CHARACTER_PACKAGE_FORMAT_1.md). Aside no longer reads Format `0`. Rewrite Packages onto Format `1`.

This document records the retired Format `0` contract for migration notes. The live contract is [Format 1](CHARACTER_PACKAGE_FORMAT_1.md). Aside does not ship or read this generation. Do not add Capability fields here.

## Scope

Format `0` deliberately supports only:

- one Character;
- one self-contained GLB model;
- required `idle`, `walk`, and `talk` Action-to-Clip mappings;
- optional static dialogue;
- optional standing Presentation;
- optional author and description.

It does not support Package code, plugins, Triggers, schedules, Scenes, Capability behaviors, SFX, voice, remote assets, or a marketplace.

Phase 3 order is:

1. validated folder Import on Windows;
2. a distributable original Character;
3. Capability language, decided in ADR-0017. Format `0` does not grow those fields.

## Folder layout

A format `0` Package is a flat folder:

```text
sleepy-robot/
├── manifest.json
├── character.glb
├── LICENSE.md       optional
└── ATTRIBUTION.md   optional
```

Required:

- exactly one file named `manifest.json`;
- exactly one `.glb`, which must be the Manifest's `model`.

Optional supporting documents are UTF-8 plain text and use one of these names:

- `LICENSE`, `LICENSE.txt`, `LICENSE.md`;
- `NOTICE`, `NOTICE.txt`, `NOTICE.md`;
- `ATTRIBUTION`, `ATTRIBUTION.txt`, `ATTRIBUTION.md`;
- `README.txt`, `README.md`.

Subdirectories, symlinks, junctions/reparse points, hidden files, extra GLBs, executable files, and unrecognized entries are invalid. Validation and copying never follow links.

## Manifest

Example:

```json
{
  "format": 0,
  "id": "sleepy-robot",
  "displayName": "Sleepy Robot",
  "version": "0.1.0",
  "author": "Example Creator",
  "description": "A sarcastic robot who encourages breaks.",
  "model": "character.glb",
  "animations": {
    "idle": "RobotIdle",
    "walk": "RobotWalk",
    "talk": "RobotTalk"
  },
  "dialogue": {
    "testAppearance": "Yes, I am awake. Technically.",
    "workComplete": "You survived another work interval.",
    "breakComplete": "Back to it.",
    "aside": "A break would improve both of our attitudes."
  },
  "presentation": {
    "rotateZDeg": 0
  }
}
```

### Required fields

- `format`: integer `0`. It is the Manifest compatibility generation, not the Package Version.
- `id`: 1–64 characters matching `[a-z0-9]+(?:-[a-z0-9]+)*`.
- `displayName`: non-empty user-facing Character name.
- `version`: valid Semantic Versioning 2.0.0 release identifier.
- `model`: safe leaf filename ending in `.glb`; it cannot contain `/`, `\`, `:`, `..`, or an absolute path.
- `animations`: an exact object with non-empty `idle`, `walk`, and `talk` Clip names.

### Optional fields

- `author`: non-empty creator credit.
- `description`: short plain-text Character description.
- `dialogue`: an exact object whose supported keys are `testAppearance`, `workComplete`, `breakComplete`, and `aside`. Values are non-empty static text.
- `presentation`: an exact object with optional finite `rotateZDeg`.

The Manifest and every nested object are strict. Unknown fields fail validation. New fields require a new Manifest Format so older apps never silently misread a Package.

## Compatibility and identity

`format` and `version` answer different questions:

- Manifest `format` identifies a Package-contract compatibility generation.
- Package `version` identifies a release of one Character Package.

This generation accepted format `0` exactly. Aside now rejects it with `unsupported_format`. The replacement is Format `1`.

Package IDs are globally unique across built-in, development, enabled, disabled, and unavailable Packages. Import rejects every duplicate. Built-in and debug IDs such as `scout`, `fox`, and `spider-man` are reserved and cannot be shadowed.

Reload is the only update path. It requires the same Package ID. A newer Package Version proceeds normally; a same-version replacement or downgrade requires a warning and confirmation.

## Resource limits

- `manifest.json`: at most 64 KiB.
- complete Package: at most 128 MiB.
- supporting document: at most 256 KiB each and included in the Package total.

Validators enforce limits from filesystem metadata and while reading/copying so a source cannot bypass them by changing during Import.

## Validation

The Rust validator is authoritative and reusable. The Tauri Import flow uses it, and the public `aside` command (`aside check` / `aside import`, see [ADR 0023](adr/0023-public-aside-command.md)) replaces the earlier `aside-character` CLI plan.

Before installation, validation must:

1. enumerate the source folder without following links;
2. enforce the flat allowlist and size limits;
3. parse the strict Manifest and validate ID and Package Version;
4. reject duplicate or reserved IDs;
5. confirm that the referenced model is the Package's only GLB;
6. parse the GLB container and glTF JSON;
7. reject external buffer, image, network, or file references;
8. reject ambiguous duplicate animation names;
9. confirm the mapped idle Clip exists.

Under Format `0`, a missing mapped walk or talk Clip stayed valid because playback played the idle Clip. A missing idle Clip was invalid. Format `1` still plays idle for a missing talk Clip, and rejects a `walk-on` Package whose walk Clip is absent.

The validator returns structured diagnostics. Each diagnostic has:

- stable `code`;
- user-facing `message`;
- optional Package-relative `path`;
- optional Manifest `field`;
- optional `remedy`.

Initial diagnostic codes include:

- `invalid_package_layout`
- `unsupported_file_type`
- `package_too_large`
- `manifest_too_large`
- `manifest_invalid_json`
- `unsupported_format`
- `unknown_manifest_field`
- `invalid_package_id`
- `invalid_package_version`
- `duplicate_id`
- `reserved_id`
- `model_missing`
- `invalid_model_path`
- `invalid_glb`
- `external_asset_reference`
- `ambiguous_clip_name`
- `idle_clip_missing`
- `reload_id_mismatch`
- `reload_same_version`
- `reload_downgrade`
- `io_error`

Settings renders readable diagnostics with copyable details. Duplicate diagnostics identify the conflicting Character and explain whether Reload, Remove, or a different ID is available.

## Managed installation

Import copies a valid Package to:

```text
<app-data>/characters/<manifest-id>/
```

The source folder remains untouched and unlinked. Aside does not retain its path.

Import and Reload first copy into a staging directory under app data, validate the staged copy again, and only then rename it into place. Failure cleans up staging and never replaces a working Package. Reload retains a backup until the swap succeeds.

Installed folders are the inventory source of truth. A versioned `character-state.json` stores only the Selected Character ID and disabled imported IDs. It does not duplicate Manifest data.

At startup, Aside scans installed Package folders. A missing or damaged Package is unavailable: it remains listed with diagnostics and can be Reloaded, Removed, or shown in Explorer, but cannot be selected. Scout becomes selected when the previous selection is unavailable.

Imported GLBs are exposed to the Appearance WebView through Tauri's asset protocol, scoped only to Aside's managed `characters` directory.

## Character management

Settings shows one unified Characters list:

- Scout is marked **Built-in**, always enabled, and cannot be Reloaded or Removed.
- Imported Characters are marked **Imported**.
- Fox and Spider-Man are marked **Development** and appear only in debug builds.

Exactly one enabled Character is Selected. Every tray, Pomodoro, and random Trigger uses it; enabled Characters are available choices, not a random pool.

Successful Import enables and selects the Character without starting an Appearance.

- **Disable** keeps the Package installed and listed but makes it ineligible for future Appearances. If selected, Scout becomes selected. Re-enable does not restore the previous selection.
- **Reload from folder…** chooses a source again, requires the same ID, validates fully, and atomically replaces Aside's copy.
- **Remove** asks for confirmation and deletes only Aside's copy. The source folder is untouched and the ID becomes available again.
- **Show in Explorer** reveals Aside's managed copy, not the original source.

An active Appearance may finish. Reload or Remove targeting its Package remains pending until the Appearance returns to Idle, then mutates files. Importing a new ID and changing Enable or selection state do not wait.

## Creator tooling and shipped documentation

The Package contract is public even though ordinary users should not need to learn it. The intended workflow is:

```text
Create a Character
  → author or generate assets
  → build a Character Package
  → validate
  → fix structured diagnostics
  → Import into Aside
```

Aside ships version-matched local documentation that Settings can open and AI harnesses can reference. The validator and this tool-neutral specification are authoritative. Future Cursor, Codex, Claude, and other harness instructions are thin adapters that teach the workflow and invoke the same validator; they do not duplicate or redefine the Package contract.

> Aside provides the stage. Users create the cast.
