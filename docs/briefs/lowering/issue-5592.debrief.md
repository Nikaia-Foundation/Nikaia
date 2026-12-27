1. **Cost:** about 70 minutes waiting for a merge of `develop` whose conflicts were in the file I had to change. Then four build cycles where two would have done: my first rule regressed `mut` arguments and branches that leave, the second missed `lent_reads`, and the third lost a bounds proof.
2. **Looked up:** where the stray `drop` is decided (`check_core_view_lists_end`), the path walk in `check_view_ends.nika`, and which fact sets mark an argument as lent.
3. **Checks:** 128 shape programs before and after (the most useful: they caught both regressions), `nikaia test --both-settings` twice, `it` view/list, unproved, clippy twice, pre-push. The first full test and clippy round was wasted, since the unproved check then forced a code change. Pre-push took over 10 minutes, so its foreground call timed out.
4. **One change:** in `builder.md`, run `unproved.nika -- --check` right after the first green probe matrix, before the long tests.
5. **Issue lacked:**
   - `wrong I7`: it tied the defect to a call inside `print`; every nested move of a list of views failed.
   - `knowledge: Lowering and lower-std | A stray ::core::mem::drop(x) in lowered code comes from facts.view_list_drops, decided in check_core_view_lists_end (check_core_stmt.nika).`
6. **Traps:**
   - `Fact: Lowering and lower-std | An argument is lent if its node is in lent_args, mut_args, relent_args or lent_reads; a branch handed to a lent parameter marks its tails in lent_reads, not the outer argument.`
   - `Fact: Tests and the gate | A test or cargo run with an older local rustc rewrites the toolchain line of checked-in nikaia.lock files; restore them before the commit.`
   - `Fact: Tests and the gate | With compiler sources staged, pre-push runs 1295 expectation tests and passes 10 minutes; run it in the background with a long timeout.`
7. **Next builder:**
   - `Fact: View list ends | Key files are check_core_stmt.nika (check_core_view_lists_end, check_core_stmt_hands_on), check_view_ends.nika (ends per path) and emit_stmt.nika (writes the drops).`
   - `Fact: View list ends | Probe each shape twice, with a fresh list and with a split() list whose source changes afterwards; 13 of 128 such programs still gave NK1343 after cfaa0f48 (2026-12-27), in the three groups of the report's Found lines.`
