Result: done
Files: crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_function.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_function.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs tests/compiler/tests/a_walk_hands_its_type_parameter_on_in_brackets.nika tests/compiler/tests/a_walk_hands_its_type_parameter_on_in_brackets.stdout
Commit: `inner[T]()` in a walk over `T: Struct` calls the copy of `inner` for the caller's type
Body: The issue itself is built in 6f08412190 (test first: a21b637319). This commit is a second defect of the same code: a call that writes the caller's type parameter in brackets made no copy of the callee, NK1343, in one file too.
Fixes: #4690
Tests: a_function_over_a_field_in_another_file (moved out of known/) and a_walk_hands_its_type_parameter_on_in_brackets, both fail on 28f5034a02 with NK1343; both settings, filters a_walk, grammar_typed, grammar_members, reflect, shape, kind, copies, bracket green; clippy, fmt, fixpoint, pre-push green
Gate: green
Deviation: check_core_pilot.nika also carries re-indentation by `nikaia fmt`, which pre-push asks of the whole file
Found: A function with a `comptime` value parameter declared in another file of the package than its call is an internal error. Probe (package `app`, src/main.nika: `fn main() throws { println(rep(3, "a")) }`; src/w.nika: `fn rep(comptime n: i64, s: String) -> String { return f"{s}{n}" }`), `nikaia run` on this run's build: error[NK1343], rustc: cannot find function `rep` in this scope. Expected `a3`, which the same two functions in one file print (ADR-333 D3, one namespace per package, Part I 9.1). Cause suspected: the value copies are recorded in the calling file's facts only, while the declaring file writes them; settle by adding the package-wide gathering of check_program_instantiations_beside (check_program.nika) for value copies.
Needs: none
Changelog: A function that takes a `meta::Field`, or a walk over a type's shape, can stand in another file of the package than the loop that calls it, and a walk can hand its type parameter on in brackets, `inner[T]()`
Issue: complete
Friction: `test --known` reports a_stream_grammar_over_stdin_compares_an_i64_item as passing but not moved, since tests/ already holds it: a stale copy in known/, not mine
Disk freed: none (project tests 2.7G, disk 37G free, no new entry over 100 MB)
Reviewed: 559f6df752713ee5040e96e41c96f4ba1652f61f5cc08e76d957985a283b6470
Pushed: local 6664c3b5ca14c2bb19206d8d4086069e3179dfa5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
Supervisor: 2026-12-24: auto-accepted (Result/Deviation as written)
