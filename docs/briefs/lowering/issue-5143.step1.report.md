Result: partial
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/check_core_args.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs tests/compiler/tests/a_handle_kept_by_a_std_method_is_read_again.nika tests/compiler/tests/a_handle_kept_by_a_std_method_is_read_again.stdout tests/compiler/tests/a_held_reach_beside_a_kept_value_is_bound_once.nika tests/compiler/tests/a_held_reach_beside_a_kept_value_is_bound_once.stdout
Commit: A shared handle kept by a method of std or read from a lent field is duplicated, and a held `?.` in a body written twice is bound twice
Body: Three defects met on the way to #5143. A `Shared` handle handed to a parameter of any type that keeps it (`rounds.push(own)`, `by_round.insert(0, own)`) was lowered as a move although its name is read again, and one on a value that copies as the value inside (`*own`); both are now decided as for a declared `Shared[T]` parameter (ADR-312 D1, D2). A handle read from a field of a lent value and handed to a parameter that keeps it was refused (`NK1131`), while storing it in a field duplicated it; now both do (D1). `all.get(k)?.peek()` before a statement, in a body the emitter writes twice, read the name of the first writing (`let __nikaia_held_2 = __nikaia_held_0`).
Part: #5143
Tests: both new tests fail on the compiler before (NK1343) and pass; 174 tests/compiler tests that name `Shared` or `SharedMut` pass at both settings
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A handle on a shared value is duplicated where a list or a map keeps it, or a field of a lent value hands it on, and its name is read again.
Issue: complete
Reviewed: 0e230bcfea4983534c060ad42f2b293821c781c2b2545ceb9319a7a6bf85a342
Pushed: local 023743d667a1b0101a8244f7706fa180051d2213
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
