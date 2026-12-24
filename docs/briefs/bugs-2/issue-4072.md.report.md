Result: done
Files: tests/compiler/tests/a_detached_task_that_only_returns_draws_no_warning.nika tests/compiler/tests/a_detached_task_that_only_returns_draws_no_warning.stdout tests/compiler/tests/a_detached_task_that_only_returns_draws_no_warning.stderr
Commit: Test: a detached task that only returns or throws draws no unreachable warning
Body: The issue's probe already passes on `develop`: "A `return` in a detached task's body draws no unreachable warning" (755456b9f1, the fix for #3540) put `#[allow(unreachable_code)]` on the task's wrap in emit_core_flow.nika and pinned a plain `return` in a_return_in_a_detached_task_draws_no_warning. This test pins the other bodies: after a pause, in every branch of an `if` and of a `match`, and a `throw`. The `match` body was refused with NK1104 before this run's first commit, "A lambda whose last statement leaves is of its `return`s' type".
Fixes: #4072
Tests: fails before: the two lambda tests and the `match` body of the new detached test fail on the before binary (NK1104, NK1245), the issue's own probe passes there; now `nikaia test --both-settings` by filter lambda, never, leave, return, unreachable, detached, _if_, match, jump, panic, branch all green; `it` modules jump_expressions, never_ends, assert, typecheck, nullable, generics, text_tiers and five more: 331 passed; clippy green, lower-std at its fixpoint, pre-push green (expectations 1100 tests)
Gate: green
Deviation: none
Found: a `let`-bound lambda of no arguments has no known type: `fn main() throws { let f = fn { return 1 }; println(f"{f()}") }` (run with `nikaia run`, `;` a line break) gives NK1245 "The compiler can't tell what type `…` is." at the `let` and NK1245 "... what type `f()` is." at the call; the same with `fn() { 1 }` and `fn() { return "a" }`, while `let f = fn(n: i64) { return 1 }` with `f(3)` prints 1. It should print 1: Part I 5.3 makes `fn { ... }` the zero-argument form, with no argument whose type is missing. Cause unknown
Found: a lambda that returns an open number in one place and `null` in another is an internal error: `fn main() throws { let xs = [1, 2, 3]; let ys: Vec[i64] = xs.iter().filter_map(fn(x) { if x > 1 { return x }; return null }).collect(); println(f"{ys.len()}") }` (run with `nikaia run`, each `;` a line break) gives NK1343 "Rustc output: mismatched types ... Expected enum `std::option::Option<_>` found type `{integer}`"; it should print 2, as it does with `let xs: Vec[i64] = [1, 2, 3]` (Part I 2.3, ADR-collections-v4 D14: a plain end beside a `null` is `Some`). `if x > 1 { return x } else { return null }` as the whole body fails alike. Suspected: `check_core_lambda_plain` in check_core_leaves.nika asks `wholly_known`, which an open number is not, so `check_core_lambda_some_at_plain_ends` marks no `Some`; settled by letting `Ty::OpenInteger` count as plain there
Needs: none
Changelog: none
Issue: wrong I13: the probe had been fixed under #3540 before the run, a duplicate Found of the same warning
Owner: none
Friction: none
Disk freed: none; target/nikaia-project-tests 3.2G, 19G free on /, new cache entries over 100 MB: none
Reviewed: ba36ee725dcca9f6be240171ff204140ef2f27159d7e3b2801093c616245e981
Pushed: local ee32340000ff38d8c46dac4b8bca0d1df012c39f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
