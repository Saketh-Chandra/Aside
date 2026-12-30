# Character Package format 1

Status: accepted. This is the single version-matched Character Package contract Aside ships. (Earlier pre-release drafts numbered `0` through `4` were consolidated into this single Format `1` specification before `1.0.0-beta.1`.)

Ordinary product language says “Create a Character” and “Import a Character”; authoring tools, diagnostics, and this specification use **Character Package**.

## Scope

Format `1` supports:

- one Character;
- one self-contained GLB model;
- a required `visit` list of Aside-owned Scene variants;
- required `idle` and `talk` Action-to-Clip mappings;
- a `walk` mapping only when `visit` lists `walk-on`;
- `plays` whole-Play counts for `talk`, `walk` (when `visit` lists `walk-on`), and optional `idle`;
- optional static `dialogue` sentence lists (including `water`, `takeBreak`, and the `longWork` Tag on `workComplete`);
- optional standing Presentation;
- optional author and description.

It does not support Package code, plugins, Triggers, schedules, Package-authored Scenes, SFX, voice, remote assets, or a marketplace.

The first Capability is `visit`. Aside selects it for every current Trigger. The Package lists the Scene variants it can perform. Aside prefers `walk-on` when that variant is listed and valid.

## Folder layout

A Character Package is a flat folder:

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

Walk-on example:

```json
{
  "format": 1,
  "id": "sleepy-robot",
  "displayName": "Sleepy Robot",
  "version": "0.1.0",
  "author": "Example Creator",
  "description": "A sarcastic robot who encourages breaks.",
  "model": "character.glb",
  "visit": ["walk-on"],
  "animations": {
    "idle": "RobotIdle",
    "walk": "RobotWalk",
    "talk": "RobotTalk"
  },
  "plays": {
    "talk": 2,
    "walk": 1,
    "idle": 1
  },
  "dialogue": {
    "testAppearance": ["Yes, I am awake. Technically."],
    "workComplete": {
      "lines": ["You survived another work interval.", "Work's finished. Take the break."],
      "longWork": ["That was a long one. Take the break."]
    },
    "breakComplete": ["Back to it."],
    "aside": ["A break would improve both of our attitudes."],
    "water": ["There's water if you want it.", "A glass of water, then I'll go."],
    "takeBreak": {
      "lines": ["You've been at this a while. Step away."]
    }
  },
  "presentation": {
    "rotateZDeg": 0
  }
}
```

In-place example:

```json
{
  "format": 1,
  "id": "still-bot",
  "displayName": "Still Bot",
  "version": "0.1.0",
  "model": "character.glb",
  "visit": ["in-place"],
  "animations": {
    "idle": "RobotIdle",
    "talk": "RobotTalk"
  },
  "plays": {
    "talk": 1
  }
}
```

### Required fields

- `format`: integer `1`. It is the Manifest compatibility generation, not the Package Version.
- `id`: 1–64 characters matching `[a-z0-9]+(?:-[a-z0-9]+)*`.
- `displayName`: non-empty user-facing Character name.
- `version`: valid Semantic Versioning 2.0.0 release identifier.
- `model`: safe leaf filename ending in `.glb`; it cannot contain `/`, `\`, `:`, `..`, or an absolute path.
- `visit`: a non-empty array of unique Scene variants. Allowed values are `walk-on` and `in-place`. Order is ignored. Listing both is valid; Aside uses `walk-on`.
- `animations`: an exact object with non-empty `idle` and `talk` Clip names. `walk` is required when `visit` lists `walk-on`, and is invalid when it does not.
- `plays`: an exact object recording how many whole Plays a visit waits (see [Play counts](#play-counts)). `talk` is required. `walk` is required when `visit` lists `walk-on`, and is invalid when it does not. `idle` is optional.

### Optional fields

- `author`: non-empty creator credit.
- `description`: short plain-text Character description.
- `dialogue`: an exact object whose supported keys are `testAppearance`, `workComplete`, `breakComplete`, `aside`, `water`, and `takeBreak` (see [Dialogue](#dialogue)).
- `presentation`: an exact object with optional finite `rotateZDeg`.

The Manifest and every nested object are strict. Unknown fields fail validation. Breaking schema changes require a new Manifest Format.

## Play counts

A Play is one pass of a Clip, from its first frame through its last frame. The next Play starts again at the first frame.

- `plays.talk` is required. It is a whole number of at least `1`. The talk step plays the talk Clip that many times. One line stays up for the whole step and does not advance to another sentence. A missing talk Clip still stands in with the idle Clip, and that step lasts the talk count of the idle Clip.
- `plays.walk` is the entrance count (the `walk` Action's count). It is required when `visit` lists `walk-on`, and invalid otherwise, matching the `walk` Clip. The count is the same on the way in and the way out, and the Character moves for the full length of those Plays. An in-place visit ignores the entrance count.
- `plays.idle` is optional. Omit it and the idle Clip is only the landing frame before the line. Set it to a whole number of at least `1` and the Character holds that many Plays at the rest spot after arriving and before the line. In-place does the same before the talk Plays.

Zero is not a valid count. There is no upper bound.

A visit uses these counts for every Trigger, including Pomodoro, random, reminder, and tray visits. Test Appearance plays the counts on the form without writing the Package. Send away still stops whichever Clip is playing and returns to the Idle phase.

## Dialogue

Each Dialogue value is either a non-empty array of non-empty sentences, or an object:

```json
"workComplete": {
  "lines": ["Work interval's done. Take the break.", "Work's finished. The break is yours."],
  "longWork": ["That was a long one. Take the break."]
}
```

- A bare single string is invalid. Use a one-element array instead (e.g. `["Still here."]`).
- In the object form, `lines` is required and must be a non-empty array of non-empty sentences.
- `longWork` is allowed only on `workComplete`. It is the Long Work Tag: a finished Work interval of at least 50 minutes. When that Tag matches and the chosen source has those sentences, they replace that key's ordinary lines. They do not add a Trigger.

Aside picks any eligible sentence except the one it just said for that Trigger, when another sentence is eligible. A Character with no Dialogue for a Trigger uses the Line catalog (Aside's default sentences for that Trigger plus any the person added). The catalog does not fill a missing Long Work Tag when that Character already has Dialogue for `workComplete`.

## Scene variants

`walk-on` slides the Character in from the Stage side on one travel Clip, speaks, and slides out. `walk` is the Clip played while Aside moves the Character. That Clip may be a walk, a swing, or another in-place performance. Aside owns the path. The travel Clip does not carry the Character across the Stage. One Clip serves both sides.

`in-place` places the Character at the rest spot on that Stage corner, plays `idle`, speaks, and the Appearance ends. There is no travel.

A swing, a web, a laser, or a glowing blade is a Clip and meshes in the GLB. A beat that leaves the model exists only after Aside publishes a variant that requests it.

## Compatibility and identity

`format` and `version` answer different questions:

- Manifest `format` identifies a Package-contract compatibility generation (currently only `1`).
- Package `version` identifies a release of one Character Package.

Package IDs are globally unique across built-in, development, enabled, disabled, and unavailable Packages. Import rejects every duplicate. Built-in and debug IDs (`scout` and `fox`) are reserved and cannot be shadowed.

Reload is the only update path. It requires the same Package ID. A newer Package Version proceeds normally; a same-version replacement or downgrade requires a warning and confirmation.

## Resource limits

- `manifest.json`: at most 64 KiB.
- complete Package: at most 128 MiB.
- supporting document: at most 256 KiB each and included in the Package total.

Validators enforce limits from filesystem metadata and while reading/copying so a source cannot bypass them by changing during Import.

## Validation

The Rust validator is authoritative and reusable. The Tauri Import flow uses it first. `aside check <folder>` wraps the same validator, including while Aside is closed, and `aside import <folder>` installs a folder that passes.

Before installation, validation must:

1. enumerate the source folder without following links;
2. enforce the flat allowlist and size limits;
3. parse the strict Manifest and validate ID, Package Version, `visit`, `plays`, and `dialogue`;
4. reject duplicate or reserved IDs;
5. confirm that the referenced model is the Package's only GLB;
6. parse the GLB container and glTF JSON;
7. reject external buffer, image, network, or file references;
8. reject ambiguous duplicate animation names;
9. confirm the mapped idle Clip exists;
10. if `visit` lists `walk-on`, confirm the mapped walk Clip exists.

A missing talk Clip remains valid because runtime Fallback plays the idle Clip during the line. Playback does not switch Scene variants. A `walk-on` Package whose walk Clip is absent fails Import. A model with no Clips fails Import.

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
- `invalid_visit`
- `duplicate_id`
- `reserved_id`
- `model_missing`
- `invalid_model_path`
- `invalid_glb`
- `external_asset_reference`
- `ambiguous_clip_name`
- `idle_clip_missing`
- `walk_clip_missing`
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
- Fox is marked **Development** and appears only in debug builds.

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

Agents author Packages against the published Scene variants. They may add as many Clips as the model needs. They may not invent a new kind of scene.

Aside ships version-matched local documentation that Settings can open and AI harnesses can reference. The validator and this tool-neutral specification are authoritative. Future Cursor, Codex, Claude, and other harness instructions are thin adapters that teach the workflow and invoke the same validator; they do not duplicate or redefine the Package contract.

> Aside provides the stage. Users create the cast.
