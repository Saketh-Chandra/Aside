---
status: accepted
date: 2026-10-21
---

# Settings can author a Package; the Line catalog speaks when Dialogue is empty

A person can add a Character from Settings by choosing a GLB. Aside reads the Clip names, the person assigns idle, talk, and the entrance, and chooses `walk-on` or `in-place`. The entrance Clip may be a walk, a fly, or a swing. The Action key stays `walk`. Aside writes a Format `1` Package with empty Dialogue and Import installs that copy. A folder that is already a Package still uses folder Import.

The Package ID is derived from the whole display name. `spider-man`, `scout`, and `fox` stay reserved, so the bare name Spider-Man is rejected. `Spider-Man No Way Home` and `Spider-Man 1` are different Packages. There is no blocklist of famous names.

Saving a real edit of an installed Character, when the Package ID is unchanged, asks with an Alert Dialog before Aside replaces its copy. Cancel returns to the steps. The file they originally picked is left alone, and Dialogue is left as it is. A name that produces a different Package ID creates another Character and does not show that dialog. A failed check keeps the installed Character. Remove and Reload keep their current confirmation.

Before Save, the person can play the choices on the form. That visit is **Make an appearance**: the GLB, `walk-on` or `in-place`, and the idle, talk, and entrance Clips they have assigned. It does not write a Package, does not replace Aside's copy, and does not change the Selected Character. The file they picked stays where it is. A name is not required, and a reserved name can still be played. The visit has no Dialogue, so the Line catalog speaks. If a Character is already on the Stage, the visit does not start. The Appearance surface opens after Settings has finished the request. Opening it during that request freezes the Settings window on Windows.

Speech uses four keys: `workComplete`, `breakComplete`, `aside`, and `testAppearance`. Each key may hold several sentences. That list is Manifest Format `2`. Aside says any eligible sentence except the one it just said for that Trigger. Scout keeps his own Dialogue. A Character with no Dialogue for a Trigger uses the Line catalog, an Aside-owned set of sentences shipped with the app. Someone adding a catalog sentence chooses the key.

Long Work is a finished Work interval of at least 50 minutes. It is a Tag on `workComplete` only. The most specific matching Tag replaces that key's ordinary lines inside the source already chosen. The catalog does not fill a missing Tag inside a Character who already has Dialogue for that Trigger.

This decision is built. Format `1` stays valid. Dialogue lists are Format `2`.

## Rejected

- Asking the person to assemble a folder and write JSON before a first Character can be added.
- A new Scene variant per fantasy (`fly-on`, `swing-on`) while Aside still slides the Character on the `walk` Clip.
- A chain of Scenes, a Package-authored beat list, or a path other than the published variants.
- Generating a fresh line on every Appearance, or requiring an on-device or cloud model. On-device generation may later fill a list. It does not run when the Character arrives.
- SQLite, FTS5, or semantic search over the lines. The Trigger and Tag are already known.
- Tracking time at the desk. The long-Work fact is the finished Pomodoro interval.
- A famous-name blocklist beyond the reserved Package IDs.
- An overwrite dialog on first add, on Remove, or on Reload.
- Saving, or installing a temporary Package, only so the person can see the Clips. The test visit plays the choices on the form and leaves Aside's copy alone.

## Consequences

- Format `1` Packages stay valid. Dialogue lists, when built, are Format `2`. Settings-created Packages omit Dialogue and stay Format `1`.
- Scout's repeated line is solved by a list in his Dialogue, not by borrowing the catalog.
- A 25-minute Work uses ordinary `workComplete` lines. A 50-minute or longer Work uses Long Work lines when that source has them.
- Folder Import, Reload, and Remove stay. The Settings editor is a second way to change Aside's copy of a Package. A test visit is a third action: it shows the form and does not change that copy.
- A chain of Scenes, another travel path, desk-time tracking, on-device generation, and the AI harness stay later. The harness writes these same keys and Tags.
