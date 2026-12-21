Result: done
Files: crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/check_walked.nika crates/nikaia-compiler/src/prover_claims.nika crates/nikaia-compiler/src/prover_state.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/lowered/check_walked.rs crates/nikaia-compiler/src/lowered/prover_claims.rs crates/nikaia-compiler/src/lowered/prover_state.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/check/host.rs tests/compiler/tests/known/an_outside_index_the_bounds_walk_proves_is_not_refused.nika tests/compiler/tests/an_outside_index_the_bounds_walk_proves_is_not_refused.nika tests/compiler/tests/known/an_outside_index_the_bounds_walk_proves_is_not_refused.stdin tests/compiler/tests/an_outside_index_the_bounds_walk_proves_is_not_refused.stdin tests/compiler/tests/known/an_outside_index_the_bounds_walk_proves_is_not_refused.stdout tests/compiler/tests/an_outside_index_the_bounds_walk_proves_is_not_refused.stdout tests/compiler/tests/known/an_outside_index_the_bounds_walk_proves_is_not_refused.stderr tests/compiler/tests/an_outside_index_the_bounds_walk_proves_is_not_refused.stderr tests/compiler/tests/known/an_outside_index_the_bounds_walk_proves_is_not_refused.bounds tests/compiler/tests/an_outside_index_the_bounds_walk_proves_is_not_refused.bounds  crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: NK1302 is not drawn for an outside index the bounds walk proves (ADR-prover-refusals-v1 D9)
Body: check_walked_outside_ranges in check_walked.nika marks an outside index record proved when bounds::proven's indices hold its list's node, and drops its NK1302; OutsideIndex gains base and by_ranges, the --bounds outside row reads "proved by the bounds walk's ranges"; Rust added for #557 / #125: the CheckWalkedPasses host method indices in check/host.rs (one call to bounds::proven, like nonnegative); WALK_VERSION 12.0.
Fixes: #3629
Tests: new tests/compiler/tests/an_outside_index_the_bounds_walk_proves_is_not_refused (committed first as known defect 8f683ff8, failed there with NK1302, passes now, both settings); --filter outside/refused/an_index/bounds both settings 493 passed 0 failed (NK1302 tests still refuse; a % 5 index on 4 items still draws NK1302); lower-std fixpoint held; cargo fmt, clippy -D warnings clean; pre-push green (walk-version after the raise).
Gate: green
Deviation: the supervisor preferred no new host plumbing; the refusal moved to check_walked.nika, but the walk's indices are only reachable through a CheckWalkedPasses method, so one Rust host method (indices) was added, as nonnegative is.
Found: none
Needs: none
Changelog: NK1302 no longer refuses an index reached by outside data when the bounds walk proves it in range (e.g. xs[b as i64 % 4] under a j >= 0 guard); --bounds names such rows "proved by the bounds walk's ranges".
Issue: the Found's own count probe already gives no NK1302 on develop (from a #1628 draft binary); the defect was reproduced with a % 4 and a u8 / 64 index instead; an index reached through a call is not covered (base -1, node ids are per file) and did not refuse on develop.
Friction: pre-push walk-version went red after the first cycle because the walk files changed; WALK_VERSION had to be raised and the lower-std cycle run again.
Disk freed: none (cache 1.3G, / 24G free of 252G, no new entry over 100 MB)
Reviewed: d35a78b8f2c3c42043acdcbc3122f99191f63ae890411f428cef5bb830b63abe
Pushed: local 35f2379305aaeb59aa35f469013e86c3e8ad0867
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
