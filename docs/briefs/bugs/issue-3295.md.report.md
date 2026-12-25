Result: done
Files: crates/nikaia-std/src/compiler/check_binds.nika crates/nikaia-std/src/compiler/check_buildtime.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_flow.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_binds.rs crates/nikaia-std/src/compiler/lowered/check_buildtime.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_flow.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_empty_list_taken_out_of_a_tuple_is_refused.nika tests/compiler/tests/an_empty_list_taken_out_of_a_tuple_is_refused.stderr tests/compiler/tests/an_empty_list_taken_out_of_a_tuple_typed_by_its_use.nika tests/compiler/tests/an_empty_list_taken_out_of_a_tuple_typed_by_its_use.stdout
Commit: Refuse an empty list a let takes out of a tuple as NK1153
Body: `fn main() throws { let (a, b) = ([], 1); println(f"{a.len()} {b}") }` gave NK1343 (rustc "type annotations needed for `(List<_>, i32)`") and now gives NK1153 naming `a` (ADR-135 D2). Cause traced: check_core_stmt_let returns into tuple_let (check_binds.nika) for a tuple pattern before the empty-list registration, so no pattern name was asked. Fix: check_core_stmt_an_empty_name / check_core_stmt_empty_in walk the pattern (flat and nested, ADR-356 shape) over a tuple literal and register the first name whose part is `[]` in flow.empty_lists; tuple_let sets that local's empty_list so its first typing use clears the mark; flow.taken_apart picks a help fitting a let that cannot carry a type (NK1136), and `_` is named "the part `_` drops".
Fixes: #3295
Pushed: local 350f905f64855478d26d2e1bb34cc4e23a447db6
Tests: new an_empty_list_taken_out_of_a_tuple_is_refused (failed before: NK1343 rustc on all three shapes, flat, `_`, nested) and an_empty_list_taken_out_of_a_tuple_typed_by_its_use (passes before and after, guards against false refusal) green at --both-settings; --filter an_empty_list, tuple (93), pattern green; lower-std fixpoint stable; clippy -p nikaia-std --features compiler clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A destructuring `let` that takes an empty list out of a tuple literal, with nothing after it saying what the list holds, is refused as NK1153 instead of reaching rustc (ADR-135 D2).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 1.2G, / 7.7G free)
Reviewed: fc407430ee36509b57ed77a19f8da52b29b42e9eb5f8e7ab942f852e28cf8318
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
