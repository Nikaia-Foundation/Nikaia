1. **What cost the most:** three build cycles where one would have done.
   - The first failed on NK1172, because my new `CheckFacts` field reused the name `copied_views`, which already exists.
   - The second built, but the new binary refused std code (NK1102/NK1105). `grown_text_of` also counts lists and sets grown by `push`/`insert`, so my tier change marked their items as owned.
   - A third was needed because my checker branch also caught map-slot views (`entry().or_insert`, #1388).
2. **What I looked up:**
   - The ADR text for D32/D33, to see whether refusing a lent source with NK2106 is meant (it is).
   - The `CHANGES` list in `tiers.nika`.
   - The `text_slot_views` / `mut_view_reads` checks.
   - The fact that `nikaia test --bless` writes no `.stderr` file that does not exist yet.
3. **Checks run:**
   - The probes on old and new binaries.
   - The two new tests at `--both-settings`, plus the fails-before run on `$NIKAIA_OLD`.
   - Filters text, given, grow, view, slot, `mut_` and cut.
   - clippy, `cargo fmt` and `pre-push.nika`.

   Wasted: the first cycle (the name clash). Of the filters, only `text` caught anything (the two slot-view regressions); the others could have been one combined run.
4. **One change:** builder.md should say that a new `CheckFacts`/`CheckFlow` field name must first be grepped for in its struct, and that the "grown" sets include collections.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not name the sibling paths a fix must leave alone (map-slot views #1388, `&mut` views, grown cuts and literals).
   - `knowledge: Lowering | grown_text_of counts names grown by push/insert/pop/..., so it covers lists and sets too, not only text.`
6. **Traps the next builder will meet:**
   - `Fact: Core | A new CheckFacts field name may already exist (copied_views is ADR-387 D1); grep the struct first, or lower-std stops with NK1172.`
   - `Fact: Core | nikaia test --bless records a new .stderr only if the file exists: touch it first.`
   - `Fact: Lowering | A let-mut text rule must exclude flow.text_slot_views and facts.mut_view_reads, or map-slot tests (or_insert) break in rustc.`
7. **For the next builder in this area:** `Fact: none`. The brief named no topic section and I measured nothing.
