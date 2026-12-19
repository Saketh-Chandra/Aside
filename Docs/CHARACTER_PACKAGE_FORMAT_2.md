# Character Package format 2

Status: accepted. Format `1` stays valid. Format `2` changes only Dialogue: each Trigger key holds a list of sentences. Format `3` keeps these lists and records Play counts. See [format 3](CHARACTER_PACKAGE_FORMAT_3.md). Format `4` keeps format `3` and adds Dialogue keys for water and take-a-break. See [format 4](CHARACTER_PACKAGE_FORMAT_4.md).

A format `2` Dialogue value is either an array of non-empty sentences, or an object:

```json
"workComplete": {
  "lines": ["Work interval's done. Take the break.", "Work's finished. The break is yours."],
  "longWork": ["That was a long one. Take the break."]
}
```

`lines` is required. `longWork` is allowed only on `workComplete`. It is the Long Work Tag: a finished Work interval of at least 50 minutes. When that Tag matches and the chosen source has those sentences, they replace that key's ordinary lines. They do not add a Trigger.

A format `1` key stays one sentence. A list in format `1` is invalid. A single sentence in format `2` is invalid.

Aside says any eligible sentence except the one it just said for that Trigger, when another sentence is eligible. A Character with no Dialogue for the Trigger uses the Line catalog. The catalog does not fill a missing Long Work Tag when that Character already has Dialogue for `workComplete`.
