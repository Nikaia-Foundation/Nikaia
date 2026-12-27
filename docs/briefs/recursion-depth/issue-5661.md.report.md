Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_types.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_types.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_list_literal_of_lambdas_is_lent_as_a_run.nika tests/compiler/tests/a_list_literal_of_lambdas_is_lent_as_a_run.stdout tests/compiler/tests/known/a_list_literal_of_lambdas_is_lent_as_a_run.nika tests/compiler/tests/known/a_list_literal_of_lambdas_is_lent_as_a_run.stdout
Commit: A list literal of lambdas is lent as a run or an array of code
Body: A run (`ref Array[fn ..]`) counts as a list of code, and a literal's lambdas are kept by the type the place declares, not by the elements' agreed type, which is unknown for a lambda whose parameter writes no type. This covers tuples and options in the list, `Array[.., N]`, methods and calls through a code value. A loop over a lent array of code no longer draws NK1245.
Fixes: #5661
Tests: the moved test fails on the unfixed 47aec6985e (NK1245 at two loops; its single shapes gave NK1343) and prints its 15 lines now at both settings. tests/compiler --filter list 554, lambda 175, array 26, run 200, walk 161: 0 failed. `code`: 1 failed in the first run, 64 passed in the rerun. `function`: 219 passed, 1 failed in both runs (`the_functions_of_a_struct_are_asked`, "the settings disagree"); alone it passes twice on the old and twice on the new binary, so no green `function` run was obtained. lower-std fixpoint, clippy, fmt, unproved --check, pre-push green. No unit test module exists for the changed files (none in nikaia-compiler, none in it/units).
Gate: green
Deviation: none
Found: a list literal of lambdas for a generic `ref Vec[fn(T) -> T sync]` is an internal compiler error; probe `fn first[T](n: T, fs: ref Vec[fn(T) -> T sync]) -> i64 { fs.len() } ⏎ fn main() throws { ⏎ let n: i64 = 1 ⏎ println(first(n, [fn(x: i64) { x + 1 }])) ⏎ }`, `nikaia run`, gives NK1343 (expected `&[Kept<(dyn for<'a> Fn(&'a i64) -> i64 + Send + Sync)>]`, found `&List<Kept<{closure}>>`), should print 1 as the checker accepts it; suspected: `a_list_of_code_wanted` in check_core_leaves.nika gives null when the type names a variable (settle: trace its answer on the probe)
Found: a list literal of text is refused where a `ref Array` of own text is lent; probe `fn ask(fs: ref Array[String]) -> i64 { fs.len() } ⏎ fn main() throws { println(ask(["a"])) }`, `nikaia run`, gives NK1102 (passing a `Vec[String]` whose items are views), likewise `ref Array[(i64, String)]` with `[(1, "a")]`; should print 1 as the same program with `ref Vec[String]` does (ADR-text-representation-v2 D4); cause unknown
Needs: none
Changelog: A list literal of lambdas can be handed to a parameter `ref Array[fn(i64) -> i64 sync]`, to an array of code, and inside tuples and options; it was an internal compiler error (NK1343). A loop over a lent array of code is accepted.
Issue: wrong I5: the `ref Vec` form with one lambda already printed 2 on 47aec6985e, only `ref Array` failed
Owner: none
Comment: #5394 its known-defect test `a_tuple_of_literals_bound_by_let_is_handed_to_a_comparing_parameter` already passes on 47aec6985e, before the fix for #5661; the test is left in `known/`
Friction: `nikaia test --known` also moved the test of #5394, moved back by hand; `the_functions_of_a_struct_are_asked` fails in a filtered run by rustc visibility warnings printed at one setting only and passes alone (suspected: fresh against cached build)
Disk freed: none (target/nikaia-project-tests 3.8G, 6.7G free, no new entry over 100 MB)
Reviewed: 5813bede25fe5e1184f11bd87345a6cc59d51b6d2244379eeac0bfb41af11b50
Pushed: local cc202bb753a6ec7d172f89b5153265e7717cfb73
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtCfjdQ7ryV9M7YSUa
