1. **What cost the most:** the batch test run under `--both-settings`. It showed 20 "settings disagree" failures, and every one passed when run alone, so I had to do a second test round. Tracing the cause in `text_tiers.nika` (about 13k lines) took a handful of greps but went straight.
2. **What I looked up:** the definition of `load` and `failing`, since the issue says "as above" and never shows them. I recovered them from #3379's test, which commit 84f13f00e added. I also looked up `source_of`, `part_root` and `field_kinds` in `text_tiers.nika`.
3. **Checks:**
   - Useful: the probe on `$NIKAIA_OLD`, `nikaia lower` of the probe, the neighbour probe (`q.nika`), one cycle, the touched tests, pre-push and the commit dry run.
   - Wasted: the batch `--filter tuple/text_/mixed` runs, whose failures were noise I believe came from load on the shared machine.
4. **One change:** builder.md could say: "a 'settings disagree' failure in a batch run is re-run alone before you read it as yours". That would have saved one round.
5. **What the issue lacked:**
   - `broke I5`: the probe says "with `load` and `failing` as above" but does not hold the full snippet; it should have the `use`-free program whole (#1824).
   - `wrong I7`: the suspected cause ("the tuple part's mixed kind does not reach the caller") was roughly right. The real cause was that `source_of` did not look through `catch`, and `part_root` asked only `place_of`.
6. Fact: Core | A batch `nikaia test --both-settings --filter X` on the shared machine can report "settings disagree" for tests that pass when run alone, so re-run each failure by name before you treat it as yours.
   Fact: Lowering and lower-std | In `text_tiers.nika`, a local's declared tuple comes from `source_of(value)` at its `let`, so an expression form `source_of` skips (it skipped `catch` until #3380) leaves the local's parts owned and the result is not widened.
7. Fact: none
