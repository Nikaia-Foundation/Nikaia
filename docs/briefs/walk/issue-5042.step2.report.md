Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/tree_build.rs crates/nikaia-compiler/src/tree_build.nika crates/nikaia/src/parser/mod.rs tests/compiler/tests/the_inner_nodes_of_a_cast_chain_have_their_own_place.nika tests/compiler/tests/the_inner_nodes_of_a_cast_chain_have_their_own_place.stdout
Commit: Every inner node of a cast chain has its own place in the span table
Body: The same gap as the operator chains of #5042, met while building it: the inner node of `a as i32 as i64` had the whole statement's place, or the enclosing expression's in the head of an `if`. The fold, written twice as a Rust closure in the grammar, is now `fold_casts` in `tree_build.nika`.
Part: #5042
Pushed: local bf59441f969dd80852fdd0f0cc9f6332ae382dd5
Tests: the_inner_nodes_of_a_cast_chain_have_their_own_place failed on the unfixed compiler and passes now under both settings; check_walk; it parser/parse_error/expr_ids/diagnostics/span/expressions/warnings_once/cast 94 passed; clippy green; pre-push green with expectations (1090 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia check --walk` gives the inner node of a cast chain (`a as i32` in `a as i32 as i64`) its own place in the file
Issue: complete
Friction: none
Reviewed: a3374dd0a6d68fdd3dc849ee6d88380cd9374283e342741d0c66e5223d496b9d
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
