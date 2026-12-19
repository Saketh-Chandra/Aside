# Character Package format 4

Status: accepted. Format `1`, format `2`, and format `3` stay valid. Format `4` keeps everything in format `3` and adds two Dialogue keys, `water` and `takeBreak`.

```json
"dialogue": {
  "water": ["There's water if you want it.", "A glass of water, then I'll go."],
  "takeBreak": {
    "lines": ["You've been at this a while. Step away."]
  }
}
```

Each of those keys is a list of sentences, or a `lines` object. A single sentence is invalid. `longWork` stays on `workComplete` only.

A visit uses the Character's own lines when Dialogue for that Trigger has a line. Otherwise it uses the Line catalog: Aside's default sentences for that Trigger plus any the person added. Format `1`, format `2`, and format `3` have no `water` or `takeBreak` keys, so those visits use the Line catalog.

Play counts stay as in format `3`. `plays.talk` is required. `plays.walk` is required when `visit` lists `walk-on`. `plays.idle` is optional.

Settings-authored Packages stay on format `3` unless water or take-a-break lines are added. Adding either key writes format `4`.
