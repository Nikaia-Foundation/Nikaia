Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: check, emit: the turn-place reads of the compiler are proved in bounds
Body: d32990226 added 2 unproved index reads in check_core_stmt.nika and 2 index and 2 overflow sites in emit_stmt.nika, over the ledger; each read is now guarded where its position arrives.
Pushed: local 0d9bbe82f751f0b1bf49cf6509b9dbb785f8b0be
Tests: unproved.nika --check current (compiler index 999, overflow 1006); a_tree_of_a_turn_gives_its_place_back_after_its_last_use and many_trees_of_one_turn_fit_a_small_budget green in both settings; clippy, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the `check --unproved-checks=error` of assets.nika takes 3.5 minutes per try
Disk freed: none
Reviewed: 9676ed7c54549c552fd32d6350d659e39258299106862f36585f2a1e37d83807
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
