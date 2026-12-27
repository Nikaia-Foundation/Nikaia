Result: done
Files: crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_guard_in_a_lambda_argument_proves_the_precondition.nika tests/compiler/tests/a_guard_in_a_lambda_argument_proves_the_precondition.stdout
Commit: A guard in a lambda handed to a function or method of the program proves a precondition
Body: The Found's probe (a lambda bound by `let f: fn(i64) -> i64 = fn(x) {...}`) already passes on develop 94dae8737: "A guard in a lambda typed by its let's fn type proves a precondition" (5f6ebba6b, Fixes #3274, a duplicate) fixed it and pins this exact probe in a_guard_in_a_lambda_proves_the_precondition. That fix left out the neighbour shape, a lambda handed to an fn-typed parameter: `fn apply(f: fn(i64) -> i64, v: i64) -> i64 { return f(v) }` + `println(apply(fn(x) { if x >= 1 { return need(x) } return 0 }, 3))` gave NK1300 "one call does not prove it" on develop. Cause traced: prover_blocks_in in prover_walk.nika put only `let`-typed lambdas into typed_lambdas. Now its Call and MethodCall arms call prover_typed_lambda_args, which types each lambda argument from the declared parameter of the program's free function or `T::m` method (prover_declared_params), via prover_typed_lambda (ADR-269 D4). It returns at once unless an argument is a lambda. An unguarded `apply(fn(x) { return need(x) }, 3)` is still NK1300.
Fixes: #3266
Tests: new a_guard_in_a_lambda_argument_proves_the_precondition (free fn + method) failed on the unfixed binary (NK1300, "2 calls do not prove it"), green with --both-settings; a_guard_in_a_lambda_proves_the_precondition green; --filter lambda 83 passed, --filter precondition 42 passed; lower-std fixpoint stable (md5 of the lowered files the same after a second build + lower-std); clippy clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A guard on a lambda's parameter now proves a callee's precondition when the lambda is handed to a function or method of the program whose parameter writes its function type (`apply(fn(x) { if x >= 1 { return need(x) } ... }, 3)`), as it already did for a lambda whose `let` writes the type.
Issue: broke I13: a duplicate of #3274, which "A guard in a lambda typed by its let's fn type proves a precondition" (5f6ebba6b) fixed with a test of this exact probe before this issue was queued; the driver filed one Found of the issue-3254 run twice
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, / 6.7G free, no new entry over 100 MB)
Reviewed: bd61042991a3da3cd2460999997a11abb1e3cc7757eda04f8325a3c46e721256
Pushed: local 365e476226595c3ad85cd33420e9715fd883b410
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
