Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_plain_lambda_changing_a_capture_inside_a_kept_lambda.nika tests/compiler/tests/a_plain_lambda_changing_a_capture_inside_a_kept_lambda.stdout
Commit: A run lambda changing a capture inside a pausing kept lambda reaches it through an AtomicPtr
Body: Cause traced, not in rustc's reach: any closure that holds a reference (`&mut acc`, `&n`), borrowed across the await of an `async fn` taking `&mut impl AsyncFnMut` inside a `Send`-boxed future, draws "Send not general enough" (pure-Rust repro without nikaia_std; sync closure returning `ready` and a boxed call future fail too, the latter E0597 "borrowed for 'static"). emit_arg_future (emit_core_args.nika) already cloned read-only captures (#2669) but left changing lambdas borrowing. Now the checker records every changed capture (`changed_captures`, check_core_args_what_a_lambda_changes), and inside a pausing kept lambda where tasks run on threads the closure takes `let acc = AtomicPtr::new(&raw mut acc)` and its body starts `let acc = unsafe { &mut *acc.load(Relaxed) }`, with `acc` read as `*acc` (scope.changed). Sound: the call ends before the capture's frame does (Part I 5.4 A), `&mut impl AsyncFnMut` makes calls exclusive, and the capture lives in the kept lambda's Send future so its type is Send. No new Rust in std. Probe `fn high(h: fn(i64) -> i64) -> i64 { return h(3) }` / `fn main() throws { let n = 2; let hi: fn(i64) -> i64 = fn(x) { let mut acc = 0; let r = high(fn(y) { acc = acc + y; return y + n }); return r + acc + x }; println(hi(1)) }` gave NK1343 "Send not general enough", now 9 (ADR-269 D22).
Fixes: #2937
Pushed: local f0ef98eab32229261dfdafff76b5034a09862342
Tests: new a_plain_lambda_changing_a_capture_inside_a_kept_lambda (i64, Vec push + nested run lambda, method receiver) failed on $NIKAIA_OLD (NK1343 x3), passes --both-settings; --both-settings filters a_plain_lambda_ (2), a_lambda_that_changes_a_capture (6), lambda_that_changes (7), kept_lambda (10), inside_a_kept (4) all green; lower-std fixpoint stable (md5 of lowered files unchanged after rebuild); pre-push green incl. expectations (847).
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Lambdas that change a capture now run inside a pausing kept lambda where tasks run on threads: a plain lambda handed to a pausing function inside a kept lambda may change a local it captures; it reached rustc as code refused with "Send not general enough" (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.6G, / 8.2G free, no new cache entry over 100 MB)
Reviewed: f11de508c196eccf2a0227dea0d7b6ae3bce7d6194e35cf44c8502fc1f07d10f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
