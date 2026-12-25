Result: done
Files: crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_core_calls.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_core_calls.rs tests/compiler/tests/a_fn_value_that_takes_code_runs_in_both_settings.nika tests/compiler/tests/a_fn_value_that_takes_code_runs_in_both_settings.stdout tests/compiler/tests/a_kept_local_fn_value_passed_on_inside_a_kept_lambda.nika tests/compiler/tests/a_kept_local_fn_value_passed_on_inside_a_kept_lambda.stdout tests/compiler/tests/a_method_taking_code_called_inside_a_kept_lambda.nika tests/compiler/tests/a_method_taking_code_called_inside_a_kept_lambda.stdout
Commit: A kept fn value handed to a pausing call runs at user-parallelism=yes
Body: At yes, a kept fn value passed as a code argument to a pausing function or method becomes `{ let __nikaia_kept = (ARG).clone(); async move |..| (*__nikaia_kept)(..).await }` (emit_core_args emit_arg_value), and the call's future is boxed as `SendBoxedIn<'_, _>` (emit_core_calls emit_call_sends_a_kept_value, function and method paths). Rustc cannot prove Send for an async-closure future generic over a capture that has a region (a borrow, or the dyn object lifetime of Kept); each half alone still fails (checked with plain rustc). No setting is touched.
Fixes: #2017
Tests: the three new tests in tests/compiler pass --both-settings, and all three failed at yes with NK1343 on the unfixed binary 58e36997a; filters kept 89, pausing 13, function_type 10, fn_value 5 pass --both-settings; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: A plain lambda that captures a local by reference and is passed to a pausing function inside a kept lambda fails at yes: `fn high(h: fn(i64) -> i64) -> i64 { return h(3) }` / `fn main() throws { let n = 2; let hi: fn(i64) -> i64 = fn(x) { return high(fn(y) { return y + n + x }) }; println(hi(1)) }` prints 6 at no, but gives NK1343 ("implementation of Send is not general enough ... &'0 i64") at yes, where ADR-269 D22 asks for 6 in both settings; suspected: emit_core_args lambda-argument emission (the async closure borrows its captures; same rustc limit as #2017), settled by moving the captures into the closure, as this fix does for a kept value
Found: A kept fn type that takes a function with a `ref` parameter fails in both settings: `fn high(h: fn(ref String) -> i64) -> i64 { return h("ab") }` / `fn len(s: ref String) -> i64 { return s.len() }` / `fn main() throws { let hi: fn(fn(ref String) -> i64) -> i64 = high; println(hi(len)) }` should print 2 (Part I 5.3, function values), but rustc says "lifetime name `'call` shadows a lifetime name already in scope" and "borrowed data escapes outside of closure"; suspected: emit_core_types, the kept fn type's nested `for<'call>`; cause not traced
Needs: none
Changelog: A function value that takes code now runs at user-parallelism=yes: a kept fn value handed to a pausing function or method is moved into its closure and the call's future is boxed as Send, so `hi(twice)` prints 6 in both settings, as it already did at no.
Issue: met I7: the suspected cause, emit_core_args' pausing path, was right but only half the fix; the call's future also has to be boxed (emit_core_calls)
Owner: none
Comment: none
Friction: target/fast/nikaia was older than HEAD, so the first probes ran on $NIKAIA_OLD
Disk freed: none (cache 560M, / 17G free; no new entry over 100 MB)
Reviewed: 5f1508afa0fdce9fff2b3da24d7fce92e97e0838288f67527270b5f20fa7efb2
Pushed: local be6afd45c9c3d07058fcb8fec85a4d4b2f1d422c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
