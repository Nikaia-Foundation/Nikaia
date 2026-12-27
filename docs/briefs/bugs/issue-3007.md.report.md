Result: done
Files: crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/emit_sums.nika crates/nikaia-std/src/compiler/ledger_ops.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs crates/nikaia-std/src/compiler/lowered/emit_sums.rs crates/nikaia-std/src/compiler/lowered/ledger_ops.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_dependency_function_failing_in_two_errors_is_caught.nika tests/compiler/tests/a_dependency_function_failing_in_two_errors_is_caught.stdout tests/compiler/tests/a_pub_parameter_at_a_raw_sink_is_from_outside.stderr
Commit: A dependency's function that fails in two or more errors is caught and handed on by its caller (ADR-280 D15)
Body: Three changes. (1) emit_sums `write_error_sums`: a sum that one of the package's own public functions fails with is now `pub` (new `sum_published`). Before, it stayed private (rustc "more private than the item"). (2) emit_core_calls `emit_core_call_unwrapped`: a call to a dependency's function or constructor that fails in two or more ways gets `.map_err(|error| match error { lib::Sum::V(error) => crate::OurSum::lib_V(error), .. })` (new `dependency_of` and `dependency_sum_opened` in emit_sums), so the caller's `catch`, `match` arms and `?` read its own sum. (3) ledger_ops `absorb_into` sorts a dependency's `fails_with` again after it adds the `lib::` prefix. Without that, `lib::X` beside `io::IoError` made a second sum with the same members in another order, and `?` could not convert it. The raw-sink expectation loses the rustc warning `__NikaiaThrows_io_IoError__process_Exit is more private than list_guarded`, the same defect. Formatting churn that `nikaia fmt` made on untouched lines was left out of the commit.
Fixes: #3007
Tests: the issue's probe prints `caught`. The new test a_dependency_function_failing_in_two_errors_is_caught covers catch with match on `lib::` members, catch of io beside own errors, and `?` out of main; it FAILED on $NIKAIA_OLD (NK1343 x4) and passes on HEAD+fix with --both-settings. Constructor `lib::Checker(..)` and method `made.run(..)` shapes, each failing two ways, were probed and print caught. Re-run and passing: dependency_error_beside_io_error_in_a_sum, a_catch_names_a_library_error*, a_dependency_error*, a_pub_parameter_at_a_raw_sink_is_from_outside (re-blessed). lower-std reaches its fixpoint with no errors; cargo fmt and clippy -D warnings are clean; pre-push is all green (expectations 859).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A package can call a dependency's public function that throws two or more named errors: `catch`, `match` on `lib::Error` arms and `?` take the dependency's error sum, which is now public, and the call converts it into the caller's own (#3007).
Issue: complete
Owner: none
Comment: none
Friction: `nikaia fmt` on emit_core_calls.nika and emit_sums.nika rewrote about 600 untouched lines (continuation-line indentation of `if a && b {` and `|| match`). HEAD's compiler files are not in the formatter's current form, so I rebuilt my hunks on HEAD's text by hand.
Disk freed: probe targets removed; target/nikaia-project-tests 1.7G, / 4.2G free (90% used); no new cache entry over 100 MB
Reviewed: d56ca2fe432beb7e5af664c0a8106d4d98253e27c0795d9a78bf2385d26a6559
Pushed: local 2006c46ccf6a15e999a804b8553e99ea919f10de
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
