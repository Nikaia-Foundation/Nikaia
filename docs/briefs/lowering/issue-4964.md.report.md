Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_lambdas.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/check_lambdas.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_kept_lambda_changes_what_it_is_lent.nika tests/compiler/tests/a_kept_lambda_changes_what_it_is_lent.stderr tests/compiler/tests/a_kept_lambda_changes_what_it_is_lent.stdout tests/compiler/tests/a_mut_lambda_parameter_of_another_type_is_refused.nika tests/compiler/tests/a_mut_lambda_parameter_of_another_type_is_refused.stderr 
Commit: lowering: a kept lambda changes the value its function type lends it `mut`
Part: #4964
Body: Two commits. Step 1 (8c9d680b0, Fixes #4964): the checker already marked the argument as an address (`relent_args`), the emitter wrote `*t` for every mention of a run lambda's `mut` parameter all the same; it now writes `t` there. The same shape with `Vec[i64]`, `i64`, a struct and `String?`, and handed to a method, an associated function, a generic function and another code parameter, failed alike and works now. This commit, two more defects of the area: a lambda kept as a value (field, typed `let`, returned, `keep` parameter) that assigns its `mut` parameter whole (`t += 5`, `xs = [x]`) was NK1343, as was one an untyped `let` bound, and rustc's "Variable does not need to be mutable" showed on correct ones; and a lambda's `mut` parameter written with its type (`fn(mut t: String)` for `fn(mut String)`) was refused with NK1102.
Tests: new a_lambda_hands_its_mut_text_parameter_on (moved out of known/ by `nikaia test --known`), a_lambda_hands_its_mut_parameter_on, a_kept_lambda_changes_what_it_is_lent (at both settings) and a_mut_lambda_parameter_of_another_type_is_refused; the first two failed on $NIKAIA_OLD, the third before its fix, the fourth's old text named `ref mut i64`. 452 tests/compiler programs with a function type, a lambda or a kept value ok; `it` kept::, lambda, closure, units::emit 104 ok; expectations, warnings, lowered-digest and clippy green; lower-std at its fixpoint.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A lambda kept as a value may assign the `mut` parameter its function type lends it, and a lambda's `mut` parameter may be written with its type, `fn(mut t: String)`.
Issue: complete
Friction: the pre-push `warnings` step names a new Nikaia warning only after the full `expectations` run, so one redundant `.clone()` cost a second build cycle.
Reviewed: ce6bce6cd1cd3fa99d923d4b1cd7795988f174f4e8da36bdc2d29818bf95e0ad
Disk freed: scratch probes only; nikaia-project-tests 3.9G, 19G free; new entries over 100 MB: rlib/e0a26771 410 MB, build-time/4f5e82b2 412 MB
Pushed: local 1640b8ce1da098f9b494e5cec676e2848b26b4fd
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
