Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/one_way_keeps_every_choice_of_code.nika tests/compiler/tests/one_way_keeps_every_choice_of_code.stdout 
Commit: A choice of function values is kept one way, wherever it stands
Body: Of the two ways that keep function values, the one of queue/meta is left; it now also covers what develop's covered (lists, tuples, the fields of a variant) and the fields leaf_lambdas, code_tails and kept_leaves with their functions are gone. A method named by its path already had one implementation left after the merge, so nothing was removed there. Fixed on the way: a lambda in an arm takes the names the arm bound, a choice stands in a list without a type or in a with, an untyped let takes a choice of tuples apart, and a function that reads its text stands in a list or a tuple of a declared type.
Fixes: #5522
Pushed: local ebe820d194 (on 7c8985d66b)
Tests: one_way_keeps_every_choice_of_code (new; refused by the binary of cc2a46cf1d with NK1103); the 42 test programs of the eight issues, both settings, green; tests/compiler filters lambda, kept, choice_of, function_value, a_function_, a_method_, code_, closure, tuple, list, text, both settings, green (a_found_length_rule_survives_a_method_holding_more_facts_than_the_cap said "the settings disagree" in two a_method_ runs beside other builds, and passed alone and in a third a_method_ run; cause unknown); it: text_tiers closures lambda function_value kept tuple 265 passed; clippy, fmt, warnings, unproved, lower-std fixpoint green
Gate: green
Deviation: none
Found: A lambda bound by an untyped let and kept later takes its capture at the let, and a read between the let and that use passes the checker and fails in rustc. Probe (nikaia run on a file, this commit's binary and cc2a46cf1d alike), lines separated by " / ": fn main() throws { / let s = [1, 2] / let g = fn(x: i64) { x + s.len() } / println(s.len()) / let h: fn(i64) -> i64 = g / println(h(1)) / } gives NK1343 at println(s.len()), "borrow of moved value: s"; expected NK2101 at that line, as a let that declares the function type and is followed by the same read gives today ("You're using s after a function kept for later took it"). suspected: check_core_a_kept_let_lambda in crates/nikaia-compiler/src/check_core_leaves.nika records the taking at the use, not at the let (check: print the span the taking is recorded with)
Needs: none
Changelog: Function values are kept one way in every place: a choice between them stands in a list, a tuple, a field, a with or an argument, its arms' own names included, and a function that reads its text stands in a list or a tuple.
Issue: complete
Owner: none
Comment: none
Friction: scripts/warnings.nika on one compiler file checks the whole package for minutes, so a loop over the changed files ran twice into its time limit; one call with all paths is the way, and the builder rules do not say so
Disk freed: none
Reviewed: ce177c91a820b2e833878dd332b11b3a0122dbf4d961bf2309ed3d0874c63653
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
