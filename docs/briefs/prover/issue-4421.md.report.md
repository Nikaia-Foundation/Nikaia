Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/fold_bound.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/fold_bound.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_fold_counter_is_proved_beside_another_structs_field_of_the_same_name.bounds tests/compiler/tests/a_fold_counter_is_proved_beside_another_structs_field_of_the_same_name.nika tests/compiler/tests/a_fold_counter_is_proved_beside_another_structs_field_of_the_same_name.stdout tests/compiler/tests/a_fold_steps_accumulator_is_of_the_folds_struct.bounds tests/compiler/tests/a_fold_steps_accumulator_is_of_the_folds_struct.nika tests/compiler/tests/a_fold_steps_accumulator_is_of_the_folds_struct.stdout
Commit: A fold counter's field is keyed by its struct, not its name alone
Body: fold_bound.nika: FbUses keys each field touch by `Type::field` (`::field` where the walk does not know the struct: a field of `self` in a method of a program struct, or of the fold step's accumulator param, is known); the init, step and merge walks record per field the structs they grow it on, and a counter is alone only if no owner outside the fold touches that field of any of those structs (any struct of that name when one is unknown). WALK_VERSION 10.7 -> 10.8 (proves more only, ADR-prover-loops-v1 D19).
Fixes: #4421
Tests: new a_fold_counter_is_proved_beside_another_structs_field_of_the_same_name and a_fold_steps_accumulator_is_of_the_folds_struct, both failed on the unfixed compiler (bounds diff: checked) and pass with --both-settings; tests/compiler --filter fold 20 passed, --filter counter 45 passed; it fold_counters:: parallel_folds:: fold_lambdas:: 27 passed (a first cut keyed only by the accumulator's struct broke fold_counters::a_method_also_called_outside_the_fold_keeps_its_checks; fixed by the walks' per-field struct sets); warnings census green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fold counters: a counter field keeps its proof when a struct of another grammar has a field of the same name (#4421).
Issue: ok; the probe shows the fix only with a fresh NIKAIA_CACHE_DIR: a minor WALK_VERSION raise keeps old kept walks in the user cache (D19, by design), so the shared cache shows the stale "checked".
Friction: the stale kept walk in the shared user cache (same WALK_VERSION major) made the first fixed build look unfixed and cost several cycles of traces; I reverted my own temporary eprintln traces in crates/nikaia/src/bounds_report.rs and bounds.rs with a per-file git checkout (only my edits were in them).
Reviewed: 4f838c900e310bec76e9849197ac40e6d6fdf06f8419734f8b5d94e7d1442693
Pushed: local 6e95b0f6d15185718fcaa5e2736cd74db8dd875f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Disk freed: none (cache 1.4G, / 14G free of 252G, no new cache entry over 100 MB)
