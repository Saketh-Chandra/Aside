# Character Package format 3

Status: accepted. Format `1` and format `2` stay valid. Format `3` keeps format `2`'s Dialogue lists and records how many Plays a visit waits. Format `4` keeps format `3` and adds Dialogue keys for water and take-a-break. See [format 4](CHARACTER_PACKAGE_FORMAT_4.md).

A Play is one pass of a Clip, from its first frame through its last frame. The next Play starts again at the first frame. Talk and entrance default to 1. The idle count is optional.

```json
"plays": {
  "talk": 2,
  "walk": 1,
  "idle": 1
}
```

`plays.talk` is required. It is a whole number of at least 1. The talk step plays the talk Clip that many times. One line stays up for the whole step. It does not advance to another sentence. A missing talk Clip still stands in with the idle Clip, and that step lasts the talk count of the idle Clip.

`plays.walk` is the entrance count: the walk Action's count. The form calls that Clip Entrance. It is required when `visit` lists `walk-on`, and it is invalid otherwise, same as the `walk` Clip. The count is the same on the way in and the way out. The Character moves for the full length of those Plays. An in-place visit ignores the entrance count.

`plays.idle` is optional. Omit it and the idle Clip is only the landing frame before the line. Set it to a whole number of at least 1 and the Character holds that many Plays at the rest spot after arriving and before the line. In-place does the same before the talk Plays. Zero is not a count. No upper bound is chosen.

Format `1` and format `2` omit `plays`. They mean entrance 1, talk 1, and idle unset. A `plays` object on those formats is invalid.

Dialogue is format `2`: each Trigger key is a list of sentences, or a `lines` object. A single sentence is invalid. `longWork` stays on `workComplete` only. Saving a Play count does not drop sentences. A format `1` sentence becomes a one-element list when the Package becomes format `3`.

A visit uses these counts for every Trigger, including Pomodoro, random, and tray visits. Test Appearance plays the counts on the form and does not write the Package. The Built-in Character has no Edit control, so it stays on the format `1` defaults. Send away still stops whichever Clip is playing and returns to the Idle phase.
