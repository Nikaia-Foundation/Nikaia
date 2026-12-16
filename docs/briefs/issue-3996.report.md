Result: done
Gate: green
Tests: new tests/compiler/tests/a_throws_function_walking_lines_fails_with_the_read_too.nika (.stdin, .stdout `2 0`: the issue's probe, a `filter` with a failing lambda over `io::lines()` walked by `count` in a function that throws `Bad`, and a `for` over `io::lines()` in one that throws `Bad`), --both-settings ok; on the pre-fix binary (8a56b0da9) both shapes drew NK1343 (`__NikaiaThrows_Bad__io_IoError` needs `Into<Thrown<Bad>>`; the `for` form: `?` couldn't convert the error to `Thrown<Bad>`), run as scratch probes before the change, no unstashed run (shared checkout); --both-settings --filter lines 36 ok, throws 33 ok, fail 118 ok, stream 56 ok; test --std --filter grammar_ 21 ok; lower-std fixpoint holds (second lower-std left lowered/ as the build read it); cargo fmt, clippy -D warnings clean, pre-push green
Deviation: the cause was wider than the issue's suspicion: no walk of a failing sequence added the sequence's set to the function's, not only one under `flow.throwing`; a plain `io::lines().count()` and a `for` over `io::lines()` in a function that also throws its own error failed the same way, so both the walk (check_core_call_on) and the `for` (fallible_step) now add it
Found: none
Needs: none
Changelog: A function that throws its own errors and walks `io::lines()` (a `for`, a walk to the end, a failing step) also fails with `io::IoError`; its error set lacked it and rustc refused the function (NK1343)
Issue: fits I1-I13; I7 settled in part: `a_walk_of_a_failing_sequence` returns early under `flow.throwing`, but it never added to the set in any case; the set is built from `CheckMethodCalls.joined` and the contracts, and no walk of a failing `Seq` fed either
Friction: none
Body: CheckState::a_walked_failure (check_fallible.nika) adds a walked `Seq`'s `fails` (but `?`, which the lambda's own calls bring) to the current function's `CheckMethodCalls.joined`, the channel a joined task handle's set already takes into the error set (throws.nika with_methods), outside a `catch` that keeps what it caught (`flow.swallowed`). Called for an eager walk of a failing sequence (check_core_call_on_described, beside a_walk_of_a_failing_sequence) and for a `for` over one not handled by a loop-end `catch` (fallible_step). check_state.nika: the `joined` doc names the walks. No new Rust: the .rs changes are lower-std output.
Files: crates/nikaia-compiler/src/check_fallible.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_fallible.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs tests/compiler/tests/a_throws_function_walking_lines_fails_with_the_read_too.nika tests/compiler/tests/a_throws_function_walking_lines_fails_with_the_read_too.stdin tests/compiler/tests/a_throws_function_walking_lines_fails_with_the_read_too.stdout
Commit: A function walking io::lines() fails with io::IoError beside its own errors
Fixes: #3996
Reviewed: 6055c54f660ca6e1939b1ccfef0c7ce7300578d669dd0c50e6f74e69cb9d74a1
Pushed: local aee20f973d191cb8d5d7739e09ee89e9bb17dc62
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
