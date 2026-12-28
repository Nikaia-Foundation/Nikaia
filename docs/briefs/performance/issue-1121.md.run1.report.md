Result: blocked
Files: none
Commit: none
Body: nothing committed. Probe run on HEAD 049b1198e (target/fast/nikaia current): the issue's program prints 4 and lowers `twice` to `fn twice(scoped: &mut impl FnMut(i64, nikaia_std::func::Kept<dyn Fn() -> i64>) -> i64) -> i64 { scoped(1, nikaia_std::func::Kept(std::sync::Arc::new(move || { 2 }))) + 1 }`, so the fix for #1120 is in. The lowering is in emit_core_types.nika `emit_code_part`, the `!runs` branch (about line 260), and on the argument side in emit_expr.nika:696 / emit_core_flow.nika:440.
Pushed: none
Tests: no build, no test run; the probes ran with target/fast/nikaia built from HEAD's sources (git log since the binary's mtime -- crates/ is empty)
Gate: green
Deviation: none
Found: a function type's own code parameter has no run-or-kept rule, and a lambda of that type may keep it today. Probe `struct Box { f: fn() -> i64 sync }` / `fn twice(scoped: fn(i64, fn() -> i64 sync) -> Box sync) -> i64 throws { let b = scoped(1, fn() { return 2 })` / `return b.f() }` / `fn main() throws { println(f"{twice(fn(at, run) { return Box { f: run } })}") }` prints `2` and lowers the lambda to `|at, run| { Box { f: run.clone() } }`. So "run" in `fn(i64, fn() -> i64 sync)` cannot be read from the type. Run versus kept is inferred from a body (ADR-277 D8, D11) or from a trait's default body and its own package's impls (ADR-277 D17), but a function type has no body and no ADR decides it. Lowering the inner type to `&dyn Fn() -> i64` breaks this program (`run` is borrowed for the call alone). The choices are: a word in the function type (for example `fn(i64, keep fn() -> i64)`, lent by default, a keeping lambda refused) or a D17-like column made from every function handed to that type. No decision yet.
Needs: supervisor decision: how a function type's own code parameter is run or kept (ADR-277 D8 and D17 cover a body and a trait method, not a function type), before #1121 can lower it to `&dyn Fn`
Changelog: none
Issue: rules-gap: the To build item "only run (not stored, not returned, not sent)" takes for granted a property a function type cannot state today. The issue should have cited the ADR that decides it, or been filed as `decision` (docs/issues.md I6)
Owner: none
Comment: #1121 Blocked on a language decision. A lambda passed for `fn(i64, fn() -> i64 sync)` may keep its inner function today (`fn(at, run) { return Box { f: run } }` runs and prints 2), and ADR-277 D8/D17 decide run-or-kept only from a body or a trait's impls. A function type needs its own rule (a `keep` word in the type, or a D17-like column) before the inner type can be `&dyn Fn`.
Friction: none
Disk freed: none; target/nikaia-project-tests 2.1G, / 12G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2428
