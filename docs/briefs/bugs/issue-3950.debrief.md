1. **Most time:** three full build cycles: one for an NK1343 my first version caused where a view of the text was still read, one lost to an NK2105 slip in my own `.nika`, one repeated after the interruption moved HEAD. I also threw away a first draft that matched callees by name.
2. **Looked up:** ADR-views-v5 D5, D9 and D37; how `text_tiers.nika` iterates (`late_*`, `flows.unlinked`, `tier_reads_changed`); the #2631 precedent; the commits for #3940 and #3944.
3. **Checks:** a probe matrix old against new, `lower-std` fixpoint, `tests/compiler` filters (view, text, literal, list), clippy, unproved, pre-push. Wasted: the `units::text_tiers::` filter (matches 0 tests), the first `--bless` (no `.stderr` file yet), and one "old" run on a binary that already held my change.
4. **Best change:** have the driver build `$NIKAIA_OLD` from a clean `git archive HEAD`, never from a working tree with a run's uncommitted edits.
5. **Issue lacked:**
   - `broke I5`: the probe's `v.len()` on text is NK1383, so it could not print 3 as copied.
   - `rules-gap`: it did not say that #3944, whose test already pins this shape, had fixed it.
   - `knowledge: Lowering and lower-std | A name a let's literal lends becomes a view through tier_lent_view in text_tiers.nika, even when nothing reads it again.`
6. **Traps:**
   - Fact: Core | After an interrupted run `$NIKAIA_OLD` may be built from a tree holding your uncommitted change, so check that it still fails your new test, else use an older `target/bins/<sha>/nikaia` whose changed files match HEAD's.
   - Fact: Probes | `nikaia test --bless` did not create a missing `.stderr` for a refusal test; create the empty file first, then bless.
   - Fact: Lowering and lower-std | Making a lent name a move in the text tiers needs a probe where a view of that name is read afterwards, or rustc refuses it as NK1343 instead of NK2305.
7. **Next builder, text tiers:**
   - Fact: Text tiers | Key files are `text_tiers.nika` (`flow_value`, `lent_whole`, `tier_taken_parts`, `decide_tiers`), `view_changes.nika` (`vc_literal_moves`, NK2305) and `keeps.nika` (`keeps_held_whole_of`, caller NK2105).
   - Fact: Text tiers | A new decision that a unit's walk reads needs a set in `TierReads`, a check in `tier_reads_changed` and a term in `settled`, or later rounds do not walk the unit again.
   - Fact: Text tiers | The first `lower-std` after a `text_tiers.nika` change took 3 min 22 s and the fast build 2 min 18 s (2026-12-26, run of #3950 on eed309244f).
