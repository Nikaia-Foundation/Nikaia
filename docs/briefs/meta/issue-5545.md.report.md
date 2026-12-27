Result: done
Files: crates/nikaia-compiler/src/check_core_leaves.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_flow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_leaves.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_flow.rs tests/compiler/tests/a_let_lambda_kept_later_runs.nika tests/compiler/tests/a_let_lambda_kept_later_runs.stderr tests/compiler/tests/a_let_lambda_kept_later_runs.stdout tests/compiler/tests/a_let_lambda_kept_later_takes_at_its_let.nika tests/compiler/tests/a_let_lambda_kept_later_takes_at_its_let.stderr
Commit: A lambda an untyped let bound takes what it captures at its let
Body: The checker recorded what a lambda of an untyped `let` takes with the span, scope, loops and branch of the later use that keeps it; it now records it as the `let` stands (`CheckLambdaLet`, `check_core_a_lambda_kept_at_its_let`), where the lowered code moves the captures. The same cause gave a false NK2105 for a `let` outside a loop kept inside it, a false NK2101 for a new value assigned between the `let` and the use, and NK1343 for a capture shadowed between them; these run now.
Fixes: #5545
Tests: a_let_lambda_kept_later_takes_at_its_let (NK2101 at the read for the issue's probe, a field, a pushed list, a second name; NK2105 for the let in a loop) and a_let_lambda_kept_later_runs (the program without the read prints 3) green with --both-settings; both fail on the compiler before the fix (87a9b6c304); tests/compiler filters lambda (165), kept (218), keep (363), took (3), ownership (60), handler (18) green at the default setting; lower-std fixpoint, cargo fmt, clippy (exit 0), scripts/warnings.nika, pre-push green
Gate: green
Deviation: none
Found: A lambda of an untyped `let` that a typed `let` keeps as a pausing `fn(i64) -> i64` and that is also called by its own name stops in rustc, NK1343 `dyn Future<Output = i64> + Send` doesn't implement `Display`. Probe (`nikaia run`, default setting, on a binary built from this commit): `fn main() throws { ⏎ let g = fn(x: i64) { x + 1 } ⏎ println(g(4)) ⏎ let h: fn(i64) -> i64 = g ⏎ println(h(1)) ⏎ }` gives NK1343 at `println(g(4))`, expected 5 and 2, which it prints with `let h: fn(i64) -> i64 sync = g`; the same with `println(g(4))` moved after `println(h(1))`, expected 2 and 5. Cause suspected: the call by name gets no `.await`, since `check_core_call.nika` counts it as pausing only when the lambda is in `run_lambdas`, not when a later use keeps it as a pausing one (`check_core_a_kept_let_lambda`, check_core_leaves.nika); to settle it, read the lowered call. The closed #5287 is the same symptom with the lambda handed to a function.
Needs: none
Changelog: A lambda bound by a `let` takes what it captures at that `let` | A read of a captured name between the `let` of a lambda and the use that keeps it is NK2101 at the read, no longer an internal compiler error (NK1343). A `let` outside a loop whose lambda is kept inside it, and a new value or a new `let` of the captured name between the two, are accepted.
Issue: complete
Friction: scripts/warnings.nika over three compiler files takes over 5 minutes (it runs `lower-std --findings` over everything) and pre-push does the same count again; `nikaia test` here rewrites the `toolchain` line of tests/compiler/nikaia.lock, since this machine has rustc 1.100.1 and the committed lock 1.101.0
Disk freed: none
Reviewed: 7c928ae9e990a07a5156f652215eb001abbd6f8c9e0527a1e98e3e3b01edf9b7
Pushed: local 8a07462bc5017c0207905592d5eaf2e4a11ef8e8
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
