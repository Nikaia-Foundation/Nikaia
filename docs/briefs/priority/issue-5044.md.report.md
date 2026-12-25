Result: done
Files: crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/throws.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/lowered/project_write.rs crates/nikaia-compiler/src/lowered/throws.rs crates/nikaia/src/project.rs tests/compiler/tests/code_that_cannot_fail_adds_no_error_to_its_caller.nika tests/compiler/tests/code_that_cannot_fail_adds_no_error_to_its_caller.stdout
Commit: Code whose type cannot fail adds no unnamed error to its caller's set
Body: The checker records a call through a parameter or bound name of code whose type has no `throws` (`sure_called`), and `with_methods` adds no `?` for it; a lambda that does fail is still refused there by NK2606. A `catch` around such a call no longer needs an `else`. Two compiler functions (`project_settings_resolve`, `project_write_ledger`) thereby get a typed error channel, so `write_ledger` in the Rust `project.rs` lost its unboxing.
Fixes: #5044
Tests: the issue's wasm32 c-library probe is refused by the old compiler and builds exp.wasm now; new test code_that_cannot_fail_adds_no_error_to_its_caller failed on the unfixed compiler (six functions with `?`) and passes; the run program of all shapes catches correctly; filters callback, function_value, throws_, from_, c_library, c_export, catch, locked, ledger at both settings green, except one failure ("the settings disagree") of a_call_in_a_loop_from_two_places_is_inlined in one of four `from_` runs, which then passed alone 3 of 3 and in two more `from_` runs, cause not found; units::project, throws, error 142 ok; clippy without errors; lower-std at its fixpoint; pre-push green (expectations 1168)
Gate: green
Deviation: the test was written straight into tests/compiler/tests/, not first committed under known/; its failure on the unfixed compiler was run instead
Found: calling a declared function that `throws` through a `let` name is an internal compiler error. Probe, `nikaia run byname.nika` on HEAD f7c1f1da86: `pub enum Broken { Bad }` newline `impl Error for Broken { fn message(ref self) -> String { return "bad" } }` newline `fn fails(n: i64) -> bool sync throws { if n > 3 { throw Broken::Bad }` newline `return true }` newline `fn by_name(n: i64) throws {` newline `let f = fails` newline `f(n)` newline `}` newline `fn main() throws {` newline `by_name(9) catch { println("caught") }` newline `}`. Today: error[NK1343] at `f(n)`, "Expected closure signature `fn(Thrown<Broken>) -> _`, found closure signature `fn(Box<dyn std::error::Error>) -> _`". It should print `caught` (ADR-351 D1: a function value carries the error set inferred for it; the checker accepts the program). Traced in the lowered Rust: `let f = fails;` keeps the function's typed channel `Thrown<Broken>`, while the call's `map_err` closure, written in `crates/nikaia-compiler/src/emit_sums.nika` (line 982), takes a `Box<dyn Error>`.
Needs: none
Changelog: Code that cannot fail adds no error to its caller | A call through a callback or a bound name whose type has no `throws` no longer puts the unnamed error `?` into the function's error set: an entry point with a callback and an error can be exported, and a `catch` around such a call needs no `else`.
Issue: complete
Owner: none
Friction: none
Reviewed: c0854fc5678138703b2e8214070a0a37f2d01629c9039cd00d1a5b2bf61e7b13
Pushed: local f88ae55649e0659ef90a9fa28454dbf1284ae104
Disk freed: scratch probes; tests cache 3.3G; / /dev/vda        252G   42G   28G  60% /
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgfVHvTvK1rSAvcPZH
Supervisor: 2026-12-25: auto-accepted (Result/Deviation as written)
