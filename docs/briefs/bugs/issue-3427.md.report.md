Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_mut_whole_number_parameter_is_a_prover_name.* tests/compiler/tests/a_mut_whole_number_parameter_a_call_may_change_is_not_followed.* tests/compiler/tests/a_proved_compound_assignment_to_a_mut_parameter_writes_through.*
Commit: 986ad86ee prover: a mut whole-number parameter is followed as a let mut is; 09a2681d1 emit: a proved compound assignment to a mut parameter writes through
Body: prover_function now follows a `mut` whole-number parameter the way it follows a `let mut` (its entry value until the first write, ADR-prover-walk-v1 D3, D15), except a name in untracked_in/pinned_in (one a call, a lambda or a task may change). The `mut self` half already proved on HEAD (#3425's stays filter). Proving `x -= 1` on a `mut x: u32` showed that emit_stmt_assign_proven wrote `x = proven::sub(*x, 1)`, which rustc refused as NK1343 (on the old binary too). It now writes `*x`, as the unproved path does (ADR-views-v5 D3); that fix is its own commit.
Fixes: #3427
Pushed: local 986ad86ee
Tests: a_mut_whole_number_parameter_is_a_prover_name drew 4x NK1300 on the unfixed binary and passes now; a_proved_compound_assignment_to_a_mut_parameter_writes_through drew NK1343 on the unfixed binary and passes now; a_mut_whole_number_parameter_a_call_may_change_is_not_followed (guard, NK1300 stays) passes; all three pass with --both-settings; lower-std fixpoint has no errors; clippy -p nikaia-compiler green; pre-push green (expectations 877)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Proofs follow `mut` parameters: a `mut x: i64` parameter is now followed by the prover the way a `let mut` is, so `fn k(mut x: i64) { if x > 0 { assert(x > 0) } }` proves; a proved compound assignment to a `mut` parameter now compiles (was NK1343).
Issue: meets docs/issues.md; its probe and Done when were exact; the `mut self` half already held on HEAD through #3425
Friction: HEAD's prover_walk.nika is not in `nikaia fmt` style (fmt rewrote 432 lines, so I wrote my hunk by hand); `--bless` does not create a new test's .stdout/.stderr (an empty file is needed first); LOWERED_DIGEST covers every lowered file, so two commits on lowered files need a lower-std run per commit to get each commit's digest
Disk freed: none; target/nikaia-project-tests 1.9G, / 5.3G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
