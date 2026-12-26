1. **Most time:** waiting on builds rather than turns. That was two `lower-std` cycles of about 5 minutes each, about 7 minutes of program tests, and one extra `lower-std` to confirm the lowered files after I undid `nikaia fmt`'s rewrite of the whole file. Tracing #716's `tier_keeping` through the 11k-line `text_tiers.nika` took about 8 turns.
2. **Looked up:** where the tier pass decides that a parameter "keeps its text" (`tier_keeping`, `a_keeping_target`, `flow_args`), and that `lent_whole` / `flows.unlinked` marks a list handed to a `ref Vec[String]`. Also that #3940's fix (a46ef93c5) had already passed the issue's probe. The brief could have named that commit.
3. **Checks run:** the probe matrix on `$NIKAIA_OLD` and the saved older binaries, two `lower-std` runs and the build, `--known`, the program tests for seven filters, the `it` `text_tiers::` tests, and pre-push.
   - The third `lower-std`, run after undoing `fmt`, was only needed because `fmt` rewrote the file. It was wasted.
   - The `keep`/`list`/`text` filter runs (about 1,100 tests) overlap a lot and were partly wasted.
4. **One change:** add to builder.md "run `nikaia fmt` on a scratch copy and diff it before formatting a compiler `.nika` in place." It would have saved the extra cycle.
5. **What the issue lacked:**
   - `broke I13`: the Found's probe already passed on develop (fixed under #3940); only the supervisor's comment named the shape that still failed.
   - `wrong I7`: the suspected cause (`keeps.nika` classify `ListLit`) was already fixed. The real cause was #716's `tier_keeping` in `text_tiers.nika` together with `lent_whole`'s unlinked positions.
   - `rules-gap`: no rule asks the driver to re-run a Found's probe on the tip before filing it.
6. **Traps:**
   - `Fact: Core | nikaia fmt crates/nikaia-compiler/src/text_tiers.nika rewrites about 440 lines of HEAD (2026-12-16), so diff fmt's output on a copy before formatting in place, and commit only your hunk.`
   - `Fact: Checker and views | A String parameter counted by tier_keeping (#716) gets a caller's re-read argument as a view (EitherText), so a list or field it fills that cannot hold views (a ref Vec[String], flows.unlinked) draws NK1103/NK1102 in the callee, not at the caller.`
7. **Work area:**
   - `Fact: Checker and views | A list lent whole to a ref Vec[String] is lent_whole -> flows.unlinked (text_tiers.nika); in the final resolution only that list's item positions are made Owned, never the parameter that feeds them through param_into, so a view argument with no re-read is still refused (dcccd0af, 2026-12-16).`
