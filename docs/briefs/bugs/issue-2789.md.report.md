Result: done
Files: crates/nikaia-std/src/compiler/check_arguments.nika crates/nikaia-std/src/compiler/check_core_call.nika crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arguments.rs crates/nikaia-std/src/compiler/lowered/check_core_call.rs crates/nikaia-std/src/compiler/lowered/ty.rs tests/compiler/tests/a_type_variable_another_argument_makes_nullable.nika tests/compiler/tests/a_type_variable_another_argument_makes_nullable.stdout
Commit: A type variable another argument makes nullable wraps the plain ones: first(null, 2) is i64?
Body: bind() (ty.nika) widens a variable bound only by `null` to the later argument's type made nullable, and a known type to its nullable when a later argument is `null`; check_arguments.nika records nullable_args (FactWrap::Constructor) for a plain argument at a type variable another argument makes nullable, so the emitter writes Some(2); check_core_call.nika copies the result of an open number beside a `null` (Clone::clone) as it does for a known copied word.
Fixes: #2789
Tests: new a_type_variable_another_argument_makes_nullable (both settings) passes; on the unfixed binary it fails with NK1245 (`second(6, null)`, `first(8, null)`), and the issue's own `first(null, 2)` drew NK1343; every tests/compiler test named *generic*/*nullable*/*option* passes in both settings; lower-std fixpoint stable; clippy clean; pre-push green
Gate: green
Deviation: none
Found: `fn second[T](a: T, b: T) -> T { return b }` `fn made() -> String { return "hi" }` `fn main() throws { let x: String? = null; let g = second(x, made()); println(f"{g ?? "none"}") }` draws NK1343 "temporary value dropped while borrowed" (on HEAD before this fix too; with this fix also `let s: String = "hi"; let b = first(s, null)`); it should print hi (Part I 2.3); the emitter writes `second(&x, &Some(__nikaia_held_0))`, the Some stays a temporary; suspected emit_core_reads.nika emit_core_hold_viewed_arguments, which holds the argument but not its nullable wrap (check: --emit-rust of the probe)
Needs: none
Changelog: Fixed: a generic call where one argument is `null` makes the type variable nullable for the others: `first(null, 2)` and `first(2, null)` are `i64?` and print as such, no NK1343 or NK1245 (Part I 2.3).
Issue: wrong I7: emit_core_args.nika emits the Some wrap correctly; the checker never asked for it (check_arguments.nika recorded no nullable_args for an argument at a type variable, and bind() kept T as null's `?` of nothing)
Owner: none
Comment: none
Friction: a separate `for argument in expanded { let var = check_arguments_var_name(wanted[argument.at].1) ?? continue; if check_arguments_nullable(argument.found) { nullable_vars.insert(var) } }` loop in check_arguments drew NK2302 "keeps `given`/`world` after this call" (prover false refusal); folding it into the existing viewed_vars while loop passed. A scratch `cp` with an unset variable left /t2.nika at the root (743 bytes, harmless test copy), which the sandbox refuses to rm
Disk freed: none; target/nikaia-project-tests absent, / 13G free of 252G, no new cache entry over 100 MB
Reviewed: 6f5db022b16ada27083c8048b9079941f56ed63f5b09a1f56e1f7e1c455a3c71
Pushed: local 0e6fa7e6448c2fdfb38aefb07d631d86c7fdb26d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
