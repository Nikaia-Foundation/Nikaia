Result: done
Files: crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/hash.rs crates/nikaia/tests/it/fixed_size_array.rs crates/nikaia/tests/it/list_literal.rs crates/nikaia/tests/it/numbers_by_use.rs tests/compiler/tests/a_list_of_open_numbers_is_placed_in_the_block.nika tests/compiler/tests/a_list_of_open_numbers_is_placed_in_the_block.stdout
Commit: A list written in number literals is placed in the task's block (ADR-327 D9)
Body: Traced: check_core_a_plain_list (check_core_stmt.nika) accepted only a Named or Tuple element, but an open integer literal is Ty::Unknown to the checker until its uses type it (check_core_expr: Expr::LitInt => Ty::Unknown), so `let mut w = [4, 5]` was never placed while `[4.5, 5.0]` and `let mut v: Vec[i64] = [4, 5]` were (probe on develop 1e5ca943d: both gave vec![4, 5]). An Unknown element now counts as plain when the binding is in flow.open_elements (ADR-285 D34: the elements are one open number, never a view). Both shapes of the issue now lower to List::from_array_in([4, 5], Place::Block) and run (15, 3). runtime/hash.nika's test list moves into the block too (lowered/hash.rs). Four it tests that pinned vec![..] for such locals passed only because of the defect; their needles now name the placed form (list_literal a_list_literal_is_a_vec, an_empty_list_a_push_answers_is_not_refused, fixed_size_array the_same_literal_is_a_vec_or_an_array_by_its_use, numbers_by_use a_lists_decided_type_is_written keeps its i64 suffix check).
Fixes: #2349
Tests: new a_list_of_open_numbers_is_placed_in_the_block failed on the unfixed binary (placed in the block: 0), green after (--both-settings); 14 placement/over-budget/view-list program tests --both-settings and 7 rust_own*/rust_lends* tests green; it list_literal:: fixed_size_array:: text_literals:: numbers_by_use:: list_repeat:: sockets:: green; nikaia-std --lib hash green; lower-std fixpoint stable; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: An unannotated list of integer literals that stays in its function (`let mut w = [4, 5]`, push, len, a `for`) is now built in the task's block like any other placeable list (ADR-327 D9).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 2.1G, disk 5.3G free; no new entries over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Reviewed: e1f5ad08d06b9d061e38fcda1510f9ca7abdb67d0c62092d543b2699fcfc095d
Pushed: local ef53204420ecb4d956e2f761de0370276508fc92
