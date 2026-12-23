Result: done
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs tests/compiler/tests/known/a_lambda_typed_by_its_words_that_fails_is_called.nika tests/compiler/tests/known/a_lambda_typed_by_its_words_that_fails_is_called.stdout tests/compiler/tests/a_lambda_typed_by_its_words_that_fails_is_called.nika tests/compiler/tests/a_lambda_typed_by_its_words_that_fails_is_called.stdout
Commit: A lambda typed by its written parameter types that fails hands back the boxed Result its call opens
Body: Probe `let h = fn(a: i64) { half(a) }; println(h(4))` (half throws Odd) gave NK1343 "expected fn(Thrown<Odd>) found fn(Box<dyn Error>) ... Result::map_err" on HEAD's binary; it prints 2 now, as `let h: fn(i64) -> i64 throws = fn(a) { half(a) }` did (Part I 5.3, ADR-351 D1). Cause traced: check_core_ops_closure (check_core_ops.nika) typed a by-words lambda `throws` (#2950) but never put it in failing_lambdas, so emit_core_flow wrote a plain closure handing back the callee's own Result, while the call site (check_core_call run_code_fails -> emit_sums box_into_channel) maps a Box<dyn Error>. Now such a lambda is a failing lambda with failing_through ["?"], so its closure names Result<_, Box<dyn Error>> and the body's `?` boxes. Also checked: uncaught failure (prints "Error: odd"), a pausing by-words lambda that fails (was NK1343 too, now 2/-1). Known test committed first (fails on the unfixed compiler with that NK1343), moved by `nikaia test --known`.
Fixes: #3761
Pushed: local fc55b39f8cb2fa569daed83e2e11a9dea7a19933
Tests: new a_lambda_typed_by_its_words_that_fails_is_called (both settings) ok, failed before with NK1343 on $NIKAIA_OLD; --both-settings filters a_lambda_parameter, a_lambda_handed_to, a_lambda_keeps, failing_lambda, function_value: 21 ok; clippy 0 errors; cargo fmt clean; pre-push green incl. expectations (990); lower-std fixpoint stable
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A lambda typed only by its written parameter types (`fn(a: i64) { half(a) }`) whose body fails can be called: it no longer stops at an internal compiler error (NK1343).
Issue: complete
Friction: none
Disk freed: none (cache 1.5G, disk 11G free, no new entry over 100 MB)
Reviewed: 90f12eb735f8fa5bb4b275646726e886374b90e3f5a8d4b565647673c3d9e7e2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
