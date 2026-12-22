Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs tests/compiler/tests/known/a_lambda_typed_by_use_is_awaited_where_called_directly.nika tests/compiler/tests/known/a_lambda_typed_by_use_is_awaited_where_called_directly.stdout tests/compiler/tests/a_lambda_typed_by_use_is_awaited_where_called_directly.nika tests/compiler/tests/a_lambda_typed_by_use_is_awaited_where_called_directly.stdout
Commit: check, emit: a lambda typed by its first use is awaited where called by name
Body: An untyped `let` lambda whose first use is a parameter that may pause is lowered as an `async` closure (`run_lambdas`, #1046), but a call of it by name was emitted without `.await`, since only parameters of code are in `scope.awaited` (emit_call_awaits_a_parameter, emit_core_calls.nika). The checker now records such calls (`run_lambda_calls`, check_core_call_unresolved: the binding's `let_lambdas` closure in `run_lambdas`) and the emitter awaits them. Probe `fn twice(f: fn(i64) -> i64) -> i64 { return f(f(1)) }` / `fn main() throws { let h = fn(a) { a + 1 }; println(twice(h)); println(h(2)) }` gave NK1343 "`{async closure body}` doesn't implement Display", now prints 3 then 3; the moved known test also covers `let x = h(5)`, a direct call before the use, and a call inside another lambda (`twice(fn(a) { h(a) * 2 })`, NK1343 "cannot multiply" before).
Fixes: #3762
Tests: known test failed on $NIKAIA_OLD (NK1343) and passes, moved by `nikaia test --known`; `nikaia test --both-settings --filter lambda` 106 passed; lower-std fixpoint (second build no-op); clippy -p nikaia-compiler clean; pre-push green (expectations 990)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: a lambda bound by an untyped `let` and typed by a use that may pause is awaited where it is called by name, instead of an internal compiler error (NK1343).
Issue: complete
Friction: none
Reviewed: 66afcb7c025e346df68a4cd6ba82ca71ca94d47646feee21650e4da7a1e1906a
Pushed: local d9593cd72e582143b46836cc6529ac59995bf357
Disk freed: none; target/nikaia-project-tests 1.5G, / 10G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
