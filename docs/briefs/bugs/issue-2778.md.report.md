Result: done
Files: crates/nikaia-std/src/compiler/emit_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_stmt.rs tests/compiler/tests/a_list_made_long_at_once_needs_its_mut_quietly.nika tests/compiler/tests/a_list_made_long_at_once_needs_its_mut_quietly.stderr tests/compiler/tests/a_list_made_long_at_once_needs_its_mut_quietly.stdout
Commit: a list made long at once keeps its mut without rustc's unused-mut warning
Body: Probe `fn fill(n: i64) -> i64 { let mut xs: Vec[i64] = []; xs.resize(n, 0); xs.len() }` printed rustc's `warning: Variable does not need to be mutable` (and dropping mut is NK1139 by Part I's mutability rule, so the mut is required); after the fix it prints only `3`. Cause traced: the block emitter in emit_stmt.nika (the ADR-270 D8 step 1 fold) turns `let mut xs = []` + `xs.resize(n, v)` into one `let mut xs = vec![v; n]` / `List::from_elem_in`, so rustc sees no change of xs; the checker's mutability list was not the cause. Fix: the folded `let mut` gets `#[allow(unused_mut)]`, as the emitter's other synthesised lets do.
Fixes: #2778
Tests: new tests/compiler a_list_made_long_at_once_needs_its_mut_quietly (empty .stderr) FAILED on $NIKAIA_OLD with the warning, ok on the fix --both-settings; a_list_not_mut_is_not_sorted_or_filled, a_changeable_run_sorts_swaps_and_fills_in_place, a_par_iter_element_over_its_block_fails_alone, precondition_carried_unproved, prove_argument_lengths_refused ok; lower-std fixpoint (second run changed nothing beyond emit_stmt.rs/lowered.rs); cargo check nikaia-std --features compiler, clippy -D warnings, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A list made `n` long by `let mut xs = []` and `xs.resize(n, v)` no longer draws a "does not need to be mutable" warning
Issue: wrong I7: the suspected cause (the unused-mut check's list of changing Vec methods in check_core_*) was false; the warning is rustc's unused_mut on the emitter's resize fold in emit_stmt.nika
Owner: none
Comment: none
Friction: a program test without a .stderr file ignores warnings, so a "no warning" pin needs an empty .stderr
Disk freed: none (target/nikaia-project-tests absent; / 17G free of 252G)
Reviewed: 4837e3a13e4ee83e43e04cb0940c0636bc36efc40311070e81daeb80fd3d4cb2
Pushed: local 9e63f6de3fd90c239a40cc4c95b132d1dce77e21
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
