Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_core_leaves.nika crates/nikaia-std/src/compiler/check_defaults.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/check_notes.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_core_leaves.rs crates/nikaia-std/src/compiler/lowered/check_defaults.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/lowered/check_notes.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_lambda_changes_its_parameter_only_where_it_is_mut.nika tests/compiler/tests/a_lambda_changes_its_parameter_only_where_it_is_mut.stdout tests/compiler/tests/a_lambda_handed_to_code_does_not_change_its_parameter.nika tests/compiler/tests/a_lambda_handed_to_code_does_not_change_its_parameter.stderr tests/compiler/tests/a_lambda_parameter_not_mut_is_not_assigned.nika tests/compiler/tests/a_lambda_parameter_not_mut_is_not_assigned.stderr tests/compiler/tests/a_lambda_parameter_not_mut_is_not_changed_by_a_method.nika tests/compiler/tests/a_lambda_parameter_not_mut_is_not_changed_by_a_method.stderr tests/compiler/tests/a_typed_lambda_parameter_not_mut_is_not_assigned.nika tests/compiler/tests/a_typed_lambda_parameter_not_mut_is_not_assigned.stderr 
Commit: A lambda's parameter not written mut is not changed where it is handed to the program's own code (NK1138)
Body: check_notes lambda_parameter now asks a non-mut lambda parameter of known, non-mut type like a named function's (ADR-094 D3), not only at a write door; new CheckFlow.at_a_std_lambda keeps lambdas handed to std methods (and_modify's fn(ref V), #684) and grammar fold parts (Part II 12.6) exempt, set in check_core_args_lambda and check_defaults_fold_part, reset in check_core_lambda's body.
Fixes: #3335
Tests: 4 new refusal tests (method call, field assign, typed let, code value) fail on the old binary (rustc NK1343) and pass now, ok test passes both, all --both-settings; filters entry 29, door 11, update 12, and_modify 1, seq_ 3, map_ 112, fold 13 green; the lambda/map_ failures seen under load pass when run alone; no tests/accepted program draws NK1138; clippy, fmt, pre-push green; lower-std fixpoint stable.
Gate: green
Deviation: none
Found: a lambda written `fn(mut b)` handed to a `fn(Box)` parameter reaches rustc: `struct Box { n: i64, } impl Box { fn bump(ref mut self) -> i64 { self.n += 1 return self.n } } fn ask(f: fn(Box) -> i64) throws { let b = Box { n: 1 } println(f(b)) } fn main() throws { ask(fn(mut b) { b.bump() }) }` gives `error[NK1343]: Internal compiler error. Rustc output: cannot borrow *b as mutable, as it is behind a & reference` on HEAD's build; the reverse (`fn(b)` to `fn(mut Box)`) draws NK1102 "fn(S) and fn(mut S) are different types"; whether this case is refused with NK1102 too or `mut` makes a local copy is no decision yet; suspected check_core_args_lambda_says_mut in check_core_args.nika (checks only a missing mut).
Needs: none
Changelog: A lambda's parameter not written `mut` is refused with NK1138 when the lambda changes it, as a named function's is (ADR-094 D3), instead of failing in rustc with NK1343; lambdas handed to `std` methods and fold parts keep their contract's typing.
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --bless` did not create a missing .stderr for a new refusal test; touching the file first made it write it.
Disk freed: 0 (cache 2.6G, 5.3G free; new entry over 100 MB: rust-library-user/453e5173 960 MB)
Reviewed: 8cb82050c6ccc19fe364cba4fdc93efd7e4d0077866fe818199e2522b3bbd47d
Pushed: local 5c192a88b76a6cf26d05d532bc4d2457d506b15f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
