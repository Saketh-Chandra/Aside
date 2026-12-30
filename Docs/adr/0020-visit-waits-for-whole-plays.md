---
status: accepted
date: 2026-11-26
---

# A visit waits for whole Plays

A visit was cutting Clips to fit fixed clocks: 1.2s to slide in, 2.2s for the line, and 1.0s to slide out. A Clip longer than its clock stopped mid-way. A talk Clip shorter than 2.2s held its last frame until the clock ended. The clocks are gone. A step waits for a whole number of Plays of its Clip. A Play is one pass from the first frame through the last frame. The next Play starts again at the first frame.

Walk-on slides in on the entrance Clip, speaks on the talk Clip, and slides out on the entrance Clip again. The entrance count is the walk Action's count. The form still calls that Clip Entrance. The count is the same both ways, and the Character moves for the full length of those Plays. The line stays up for the whole talk step. One line covers that step even when talk is two or more Plays. It does not advance to another sentence. In-place ignores the entrance count: the Character is already at the rest spot, then the talk Plays run.

The idle Clip is the rest at that spot, not the Idle phase. Its count is optional. Unset, the idle Clip is only the landing frame before the line. Set, walk-on holds that many Plays at the rest spot after arriving and before the line, and in-place does the same before the talk Plays. Talk and entrance default to 1. Those counts are whole numbers of at least 1. Idle, when set, is a whole number of at least 1. Zero is not a count, and no upper bound was chosen. A missing talk Clip still stands in with the idle Clip, and that talk step lasts the talk count of the idle Clip. A missing idle Clip still fails the visit.

The counts belong to the Character. Manifest Format `3` records them. Format `1` and Format `2` stay valid and mean entrance 1, talk 1, and idle unset. Format `3` keeps Format `2`'s Dialogue lists. Saving a play count does not drop sentences. Test Appearance plays the counts on the form and does not write the Package. The Built-in Character has no Edit control, so it stays on the Format `1` defaults. Send away still stops whichever Clip is playing and returns to the Idle phase.

This decision is built. The counts are now part of [CHARACTER_PACKAGE_FORMAT.md](../CHARACTER_PACKAGE_FORMAT.md) (originally introduced as Format `3` before pre-beta consolidation).

## Rejected

- A seconds field on each Clip. A typed time can stop a Clip mid-way again.
- Keeping the clocks and speeding or slowing the Clip so it finishes on the clock. The picture would complete, and the performance would be rushed or stretched.
- Whole Plays only on Test Appearance. Pomodoro, random, and tray visits would still stop Clips on the clocks.
- An idle hold of 1 Play on every Character. Fox's idle and talk Clips are both Survey, so the rest and the line would be the same Clip twice, and every installed visit would grow a rest it was not authored with.
- Remembering the counts only on this installation. A copied or reloaded Package would not carry the timing.
- A new Scene variant, or a beat list authored in the Package. The published variants stay `walk-on` and `in-place`.

## Consequences

- Built. A visit step waits for whole Plays. The 1.2s, 2.2s, and 1.0s clocks are gone.
- Format `1` and Format `2` Packages do not gain an idle hold. At 1 Play their slides and line take the Clip's own length. Scout's walk Clip is 1.333s and the talk Clip is 1.458s, so a walk-on visit is 4.125s. The line no longer stays up by holding the last frame until 2.2s. Fox's slides become one Play of the 0.708s walk Clip, and the line runs the full talk Clip.
- An author who sets idle to 1 adds that Clip's length as a rest before the line. With idle unset, walk-on is the entrance Clip, the talk Clip, and the entrance Clip again.
- The consolidated contract is [CHARACTER_PACKAGE_FORMAT.md](../CHARACTER_PACKAGE_FORMAT.md).
- Chains of Scenes stay later, as in [ADR 0018](0018-settings-authored-package-and-line-catalog.md).
