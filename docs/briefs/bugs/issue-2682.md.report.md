Result: done
Files: crates/nikaia-std/src/compiler/check_core_call_on.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_call_on.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs tests/compiler/tests/a_lambda_no_use_typed_has_no_methods.nika tests/compiler/tests/a_lambda_no_use_typed_has_no_methods.stderr
Commit: A method call on a lambda no use typed is NK1171 in the checker, not a rustc NK1343 (Part III C.1)
Body: Reproduced on develop ae9ea74ae: `let h = fn(a) { a + 1 }; let y = h.nope()` gave NK1343 "no method named `nope` found for closure"; Part III C.1 says NK1171. Cause traced as the issue said: check_core_ops_closure hands back Ty::Unknown for a lambda no place typed, so check_core_call_on's `!has_name` branch reached check_core_call_on_code, which refused only Ty::Fn. Fix: check_core_stmt_let records the binding of a `let` without a type bound to a lambda whose type stays unknown (CheckFlow.untyped_lambdas, by binding id); check_core_call_on_code also treats an unknown receiver as code when it is a lambda written in place or such a binding (check_core_call_on_a_lambda), with its own NK1171 wording for the in-place lambda. A lambda typed by its first use (D5) was already Ty::Fn and refused before. `h(1)` on such a lambda stays NK1245, as Part I 5.3 and ADR-lambdas-v2 D5 say where no use types the argument.
Fixes: #2682
Tests: new tests/compiler/tests/a_lambda_no_use_typed_has_no_methods (let-bound `.nope()`, `.len()`, in-place `(fn(b) { b * 2 }).nope()`) green at both settings, failed on $NIKAIA_OLD (three NK1343); code_has_no_methods green at both settings; `nikaia test --filter lambda` 74 passed; lower-std fixpoint clean (second lower-std, rebuild a no-op); pre-push green
Gate: green
Deviation: none
Found: a lambda whose parameter no use types and that is never called or handed on passes the checker and fails in rustc: `fn main() throws {\n    let h = fn(a) { a + 1 }\n}` gives NK1343 "Rustc output: type annotations needed" on a binary built from ae9ea74ae plus this fix; Part I 5.3 and ADR-lambdas-v2 D5 say "where no use declares a type, NK1245 stands and names the argument"; suspected: check_core_ops_closure (check_core_ops.nika) leaves an untyped parameter Ty::Unknown in unknown_bound without the NK1245 that names it, when check_core_stmt_lambda_by_use finds no use
Found: Part I 5.3 writes a typed lambda parameter `fn(x: i64) { … }`, but the parser refuses it: `fn main() throws {\n    let h = fn(a: i64) { a + 1 }\n    println(f"{h(1)}")\n}` gives "error: Expected `)` here, but found `:`." on a binary built from ae9ea74ae; either the parser lacks the form or 5.3's *Their types: written* line is stale, no decision yet; suspected: the lambda parameter rule of the parser's grammar block
Needs: none
Changelog: A method called on a lambda no use typed (`let h = fn(a) { a + 1 }; h.nope()`, or one written in place) is refused by the checker with NK1171, no longer by rustc as an internal error.
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --bless` on a new program that fails to check writes no `.stderr`; I copied the expected refusal out of the failure text by hand
Disk freed: none (target/nikaia-project-tests 556M, / 11G free, no new entry over 100 MB)
Reviewed: 44f54c7619ca7cb385d8dbb70f0410c7d57996a17485801228c02770424ab057
Pushed: local f9f4d637ac4bf0c0524148f680126f5fcd8833f3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
