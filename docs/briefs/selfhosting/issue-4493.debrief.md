1. **Most turns:** tracing the second cause. The NK1335 on `hidden` came from an untyped `let` over `.clone()`. I only saw it after writing `: collections::BTreeSet[String]` by hand and watching it pass. Second-most: `nikaia fmt` rewrote 270 lines of text_tiers.nika, so I restored HEAD's copy and reapplied my edits by hand.
2. **Looked up:** ADR-views-v5 D8 and D16 (what `from` means on a built result). Also where a written `from` turns a result into a view (text_tiers `hb_fn`) and how views.nika's `rsrc_*` walk types locals. The issue's suspects, keeps.nika and emit_function.nika, sent me to the wrong place first.
3. **Checks run:** the issue probes (a/b/c), split probes per shape, two known tests, one `lower-std` cycle plus the fixpoint, clippy and `cargo fmt`. Then `test --known`, the both-settings runs, the from/view_/lent filters (588 tests) and pre-push. **Wasted:** the empty `--lib views:: text_tiers::` unit run (0 tests; the code is lowered) and one placeholder background wait.
4. **Change that would save most:** a builder.md line saying `nikaia fmt` on an older compiler `.nika` reformats unrelated code. Fmt a scratch copy and compare only your hunks.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (keeps/emit_function) was false. The causes are text_tiers `hb_fn` and the views rsrc walk's untyped `let`.
   - `broke I7`: there was no settling check for the suspicion.
   - `broke I5`: it merged two defects in one Found. The `from` on a built result is independent of the cloned-set lookup.
6. Traps the next builder will meet:
   - `Fact: Lowering | tier_written_type returns null for path-qualified names (collections::BTreeSet), so an untyped let of such a type is untyped in views' rsrc walk and its method arguments count as stored.`
   - `Fact: Core | nikaia fmt on text_tiers.nika (and other older compiler .nika) rewrites hundreds of unrelated lines; fmt a scratch copy and keep only your hunks (#4100).`
   - `Fact: Core | nikaia test --known --project tests/compiler --filter NAME promotes one known defect at a time and says whether the commit may write Fixes #N.`
7. For the next builder in this work area:
   - `Fact: Views and lent results | a written from makes the result a view in text_tiers hb_fn, except where every way out is a struct, list or tuple literal (hb_every_way_out_built, 743ecdb4, 2026-12-21).`
   - `Fact: Views and lent results | the from/view_/lent filters of tests/compiler ran 154/229/205 tests, all green, at 743ecdb4 on 2026-12-21.`
