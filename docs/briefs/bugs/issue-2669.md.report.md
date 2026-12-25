Result: done
Files: crates/nikaia-std/src/compiler/check_core_args.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_lambdas.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_flow.nika crates/nikaia-std/src/compiler/emit_state.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_args.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_lambdas.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_flow.rs crates/nikaia-std/src/compiler/lowered/emit_state.rs tests/compiler/tests/a_plain_lambda_capturing_a_local_passed_on_inside_a_kept_lambda.nika tests/compiler/tests/a_plain_lambda_capturing_a_local_passed_on_inside_a_kept_lambda.stdout
Commit: A plain lambda run inside a pausing kept lambda owns its captures at user-parallelism=yes
Body: The checker now records the captures of each run lambda (facts.run_lambda_captures), and emit_flow_kept counts the pausing kept lambdas it is inside. At yes, emit_arg_future writes a run lambda that is inside one and changes no capture as { let n = n.clone(); async move |..| .. }. Owned captures avoid rustc's "Send not general enough" on a borrowed capture (NK1343).
Fixes: #2669
Pushed: local 934d922538cd55e1627858c5f670dce973f7b048
Tests: the new test a_plain_lambda_capturing_a_local_passed_on_inside_a_kept_lambda (four shapes: fn, String capture, method, struct) passes --both-settings and failed on the unfixed binary 954ca213474b with "Send not general enough" x3; --filter kept_lambda 9 passed; --filter in_both_settings 1 passed; lower-std fixpoint; clippy and fmt clean; pre-push green
Gate: green
Deviation: none
Found: A run lambda that changes a capture inside a pausing kept lambda still fails at yes: `fn high(h: fn(i64) -> i64) -> i64 { return h(3) }` / `fn main() throws { let n = 2; let hi: fn(i64) -> i64 = fn(x) { let mut acc = 0; let r = high(fn(y) { acc = acc + y; return y + n }); return r + acc + x }; println(hi(1)) }` prints 9 at no and gives NK1343 "Send not general enough" at yes; ADR-269 D22 asks for 9 in both settings. Hand-written Rust shapes tried, each still refused: async move over references, a boxed call future (E0597), a closure returning std::future::ready, a helper async fn. Suspected in emit_core_args emit_arg_future. How a changed capture crosses (a shared cell?) has no decision yet
Needs: none
Changelog: A lambda passed to a pausing function or method inside a kept lambda that pauses now runs at user-parallelism=yes; its closure owns clones of what it captures (#2669).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests 556M, / 10G free; no new cache entry over 100 MB
Reviewed: 04615ce51ee28e7993e7994f86bd649d6f2c9ff23b965eaaa758a8fd3bb9608d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
