Result: done, `error.nika` was the last part of #3932; four commits, local
Files: crates/nikaia-compiler/src/check_arm_leaves.nika crates/nikaia-compiler/src/check_core_places.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/declared.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arm_leaves.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia-compiler/src/lowered/declared.rs crates/nikaia-std/src/lib.rs crates/nikaia-std/std.contracts packages/parser-generator/runtime/error.nika packages/parser-generator/runtime/lowered.rs packages/parser-generator/runtime/lowered/error.rs packages/parser-generator/runtime/nikaia.proofs tests/compiler/tests/a_cut_of_a_field_that_views_bytes.nika tests/compiler/tests/a_cut_of_a_field_that_views_bytes.stdout tests/compiler/tests/self_as_an_impl_result_is_the_impl_type.nika tests/compiler/tests/self_as_an_impl_result_is_the_impl_type.stdout tests/compiler/tests/u8_has_the_integers_arithmetic_names.nika tests/compiler/tests/u8_has_the_integers_arithmetic_names.stdout 
Commit: The parser generator's runtime in Nikaia: the error of a parse (#3932)
Fixes: #3932
Pushed: local 02f5c9109c 4230db05eb d304e8e3f0 8557597222
Tests: `nikaia test --std` 370 passed (22 new for `error`, expected texts from the Rust source's own output); the three new compiler tests pass at both settings and fail on the unfixed compiler; no full suite; tested on the final state, not on each commit
Gate: green (clippy, fmt, pre-push, unproved ledger unchanged, warnings none above the census)
Deviation: `render*` take the source as `Bytes`; `external`, `refusal`, `fail` take the message as `String`; `clippy::collapsible_match` joined the allow list of `parser_runtime` in `crates/nikaia-std/src/lib.rs`; `Lines.excerpt` has a guard that never holds, only there so the prover sees the bounds
Found: `a_struct_built_in_a_steps_lambda_over_a_lent_list_views_it` failed once with "the settings disagree" in the batch `lent` (320 of 321), then passed every rerun; cause not found; `trait Made { fn maybe(n: i64) -> Self? sync }` gives NK1343; `Shelf::holding(8).item + 1` on a generic type gives NK1245, with `let n: i64 = 8` it builds; the prover reads neither `.clamp` nor that a `find` result lies within the length
Needs: none
Changelog: A static call of a function that answers `-> Self` builds, `u8` has `max`, `min`, `clamp`, `pow` and the other integers' arithmetic names, and `cut` works on a struct's field that views a `Bytes`.
Issue: none
Friction: `scripts/warnings.nika` given a directory counts 0 files and says green; it wants file paths
Disk freed: 122M of scratch
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
