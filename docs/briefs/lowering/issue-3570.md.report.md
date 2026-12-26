Result: done
Files: crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_copy_per_type_reads_a_parameter_only_in_the_arms_it_keeps.nika tests/compiler/tests/a_copy_per_type_reads_a_parameter_only_in_the_arms_it_keeps.stdout tests/compiler/tests/a_copy_per_type_reads_a_parameter_only_in_the_arms_it_keeps.stderr
Commit: A copy per type does not warn of a parameter only the arms it drops read
Body: emit_function writes `#[allow(unused_variables)]` before each parameter of a copy per type (walk.specialising) that the written body mentions (host.block_mentions); a parameter no arm reads keeps rustc's warning (probe `fn g[K](k: K) -> i64 sync { K::name.len() }` still warns). The issue's probe as written no longer makes copies (a bare kind test is lowered once with is_text since its filing); a copy is still made when the function also asks `K::name`, which the new test covers. Item 2 already held: #3558 allows unused_parens at the crate root (EMIT_PROGRAM_GLOB_SHADOWING).
Fixes: #3570
Pushed: local 98dcef0bbce67da9bf6b8255a85c866462f8149d
Tests: new a_copy_per_type_reads_a_parameter_only_in_the_arms_it_keeps fails on the unfixed compiler (three `Unused variable: k` warnings), passes now; filters a_kind_arm, reflect, shape, a_function_takes_a_reflected_field, wide_makers: 22 passed; lower-std fixpoint; clippy clean; pre-push green incl. expectations (948 tests)
Gate: green
Deviation: To build item 2 (parentheses) not built: the warning is already gone since #3558 allowed unused_parens crate-wide
Found: none
Needs: none
Changelog: A copy per type no longer warns that a parameter is unused when only arms of other types read it.
Issue: wrong I7: the issue's probe already passed on HEAD (the bare kind test is no copy any more); the suspected #[allow(non_snake_case)] site was the right place, the parentheses item was settled by #3558
Owner: none
Comment: none
Friction: none
Disk freed: none (cache 477M, 49G free, no new entry over 100 MB)
Reviewed: a41dac7459526b4b47ba213653a66d67c043118f4badcf2475814e609d6212c9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
