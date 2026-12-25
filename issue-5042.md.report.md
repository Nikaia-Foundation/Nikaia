Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/tree_build.rs crates/nikaia-compiler/src/tree_build.nika crates/nikaia/src/parser/mod.rs tests/compiler/tests/known/the_inner_nodes_of_an_operator_chain_have_their_own_place.nika tests/compiler/tests/known/the_inner_nodes_of_an_operator_chain_have_their_own_place.stdout tests/compiler/tests/the_inner_nodes_of_an_operator_chain_have_their_own_place.nika tests/compiler/tests/the_inner_nodes_of_an_operator_chain_have_their_own_place.stdout
Commit: Every inner node of an operator chain has its own place in the span table
Body: The cast chain (`a as i32 as i64`) had the same gap and is fixed in its own commit (issue-5042.step2.report.md). `fold_binary` takes the chain's start and each step's end and puts `.at(start, end)` on every node, as `fold_postfix` does (the cause the issue names, confirmed). All levels, comparisons included, and the copy of the levels in the head of an `if`/`while`. The operator's own span, which messages and side tables read, is unchanged; the outermost node keeps its place. Existing Rust (the grammar block of the parser) changed in place. No expected output of an existing test changed. The known defect moved into `tests/` by `nikaia test --known`.
Fixes: #5042
Pushed: local b47763fede68aae25dbe0f736158cb63fa9c54de
Tests: the_inner_nodes_of_an_operator_chain_have_their_own_place failed on the unfixed compiler and passes now under both settings; check_walk; it parser/parse_error/expr_ids/diagnostics/span/expressions/warnings_once 86 passed; clippy green; pre-push green with expectations (1090 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia check --walk` gives every inner node of an operator chain (`a + 2` in `a + 2 + 3`) its own place in the file instead of the whole statement's
Issue: complete
Friction: none
Disk freed: none
Reviewed: 7b38f6a8089dbb42bbb6ac0ee5907f497e6314aa035864c481838faac1dd5655
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
