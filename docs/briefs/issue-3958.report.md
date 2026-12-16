Result: done
Gate: green
Tests: new tests/compiler/tests/a_kept_let_mut_over_an_owned_field_takes_it.nika fails on the unfixed compiler (target/fast from f672391f6: NK1131 "the view of `t.items`/`t.code`, which is only borrowed", and rustc's NK1343 for the struct of numbers) and passes with --both-settings after; tests/compiler --both-settings --filter view 407 passed, --filter let_mut 34 passed, --filter move 83 passed; root `test --std --filter grammar_` 21 passed; lower-std fixpoint (already what this compiler lowers to); cargo fmt, clippy -D warnings clean; cargo test -p nikaia-compiler --lib check_core_stmt:: and check_function:: 0 tests; pre-push green
Deviation: the probe's `let mut t` now draws the lint "Variable does not need to be mutable" (true: nothing changes `t`, `xs` takes its field); the test keeps `let mut t` because a plain `let t` takes the #1142 path and would not test this fix
Found: none
Needs: none
Changelog: A kept let mut over a field of an owned local takes the field | `let mut xs = t.items` over a `let mut` the function owns, returned (by `return` or as the body's last value) or put away, now takes the field (ADR-views-v5 D23) where it drew a false NK1131 "only borrowed"; one over a struct of numbers that is kept is a copy, where it drew rustc's NK1343.
Issue: wrong I7: `return` was already counted in `kept_names` (check_function_kept_names); the causes were that a kept `let mut` over a part of an owned `let mut` was never `moved_out` (only one over a plain `let`, #1142), that a struct of numbers was viewed even when kept, and that a body's last value was not counted as kept
Friction: none
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_kept_let_mut_over_an_owned_field_takes_it.nika tests/compiler/tests/a_kept_let_mut_over_an_owned_field_takes_it.stdout
Commit: A kept let mut over a field of an owned local takes the field
Fixes: #3958
Reviewed: c278d71f86d090c1ce23364b60f9703ae5f18d3e55c2cefa0ba4d46f5572436c
Pushed: local fd1ef689853c0915d4b6d861ae0009b6e7f20a21
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
