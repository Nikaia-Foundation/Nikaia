Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_tree_bound_in_a_turn_and_only_lent_is_not_walked_at_its_end.nika tests/compiler/tests/a_tree_bound_in_a_turn_and_only_lent_is_not_walked_at_its_end.sharing tests/compiler/tests/a_tree_bound_in_a_turn_and_only_lent_is_not_walked_at_its_end.stdout
Commit: check, emit: a tree a `let` binds in a turn and only lends is not dropped box by box
Body: ADR-327 D18 leaves out the drop of a value built whole in the turn; the emitter did so only for `check(make(d))`, not for `let t = make(d)`. Such a `let` (not `mut`, every later mention an argument lent to a call) is now a view of a ManuallyDrop; every other `let` keeps its drop. Merging onto red/next at 896f602ef conflicts only in the generated lowered.rs.
Fixes: none
Tests: the new test fails on the unfixed compiler and passes; nikaia test --filter tree 20, box 30, _turn_ 15, lent 207 passed; clippy -D warnings clean; pre-push green (expectations 989 tests); callgrind, a tree of depth 14 built and counted twice, 12 turns: 69,216,268 to 29,209,060 Ir. The full suite was not run.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A tree a `let` binds in a loop and that is only lent after is no longer walked to free it box by box: the turn's end gives its memory back whole, as for a call's result handed on directly (ADR-327 D18)
Issue: complete
Pushed: local 70b106996eeb63df0cf25cf29fd3a4c894bb5aa6
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
