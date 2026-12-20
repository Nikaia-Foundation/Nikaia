Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered/comptime_tree.rs crates/nikaia-std/src/compiler/lowered/project_tests.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/known/a_match_on_a_bool_guards_its_arms_as_an_if_does.nika tests/compiler/tests/known/a_match_on_a_bool_guards_its_arms_as_an_if_does.stdout tests/compiler/tests/a_match_on_a_bool_guards_its_arms_as_an_if_does.bounds tests/compiler/tests/a_match_on_a_bool_guards_its_arms_as_an_if_does.nika tests/compiler/tests/a_match_on_a_bool_guards_its_arms_as_an_if_does.stdout
Commit: A match on a bool guards its arms as an if does, in the bounds walk and the prover
Fixes: #3743
Changelog: Bounds: a `match` on a bool is a guard of its `true`/`false`/`else` arms, as an `if` is: the index it guards is proved, and a call whose arguments the guard rules out is no longer refused NK1207.
Reviewed: 0e24606871ba4a4d23821cd77617bd46fbf12eb5fd4f0030989342e31ee3d234
Pushed: local 698a6976ca875982d625215e9d50496098eee159
Body: Two walks lost a bool match's arm condition. bounds_walk.nika (`bounding_expr`, `Expr::Match`) now assumes the value in a `true` arm, its negation in a `false` arm, and the remaining side in an `else` after a guardless `true`/`false` arm, so `--bounds` proves the index. prover_walk.nika `prover_calls_in` and `prover_blocks_in` walked arms in the outer scope, unlike `prover_match`; they now add the arm's fact and path through the new `prover_bool_arm_fact`. Before, `pick(words, 5)` drew a false NK1207. Now std's project_tests.nika `project_tests_first_difference` (`wanted[at]`, `found[at]`) and three comptime_tree.nika sites lower to proven reads. Known defect committed first ("Known defect: a match on a bool is not a guard of its arms in the bounds walk"), moved into tests/ by `nikaia test --known`.
Tests: known test failed on the unfixed compiler (`check --bounds`: lines 4 and 26 `checked` D11; `run`: NK1207 at `pick(words, 5)` and `pick_else(words, -1)`), passes now and `--known` moved it, its .bounds blessed (4 of 4 proved); lower-std fixpoint stable (same diff hash after a second build); cargo clippy -D warnings clean; pre-push all green incl. expectations (843 tests)
Gate: green
Deviation: the decision's items 2-4 (else-if negation and `j == x.len() ||` at project_tests.nika:1137/1140, std preconditions for fix.nika:176/281 and modules.nika:430, p2 left as is) are not built here; this issue's Found and Done when name only the match guard. Simple shapes of item 2 already prove on HEAD (`if j < 0 || j >= xs.len() || xs[j] == 0`, `else if xs[j] == 3` after `if j < 0 || j >= xs.len() { return }`, `if j == xs.len() || xs[j] == 0` after `j <= xs.len()`); the std site at 1137 also needs the loop condition `i < wanted.len() || j < printed.len()` split by case
Found: none
Needs: none
Issue: broke I8: the supervisor decision put four To-build items for six std sites (#1628's work) into an issue whose Found, title and Done when cover only the match guard; the other items need issues of their own; wrong I7: the cause was not only in the bounds walk: the prover's `prover_calls_in`/`prover_blocks_in` also walked a `let`/`return` value's match arms without the arm's fact, which gave a false NK1207 at calls
Comment: #1628 The match-guard site (project_tests.nika `project_tests_first_difference`) is proved since "A match on a bool guards its arms as an if does, in the bounds walk and the prover"; the other five sites from #3743's supervisor decision (project_tests.nika:1137/1140, fix.nika:176/281, modules.nika:430) are not built and need their own issues
Friction: none
Disk freed: none; target/nikaia-project-tests 830M, / 8.7G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Supervisor: 2026-12-13: auto-accepted (Result/Deviation as written)
