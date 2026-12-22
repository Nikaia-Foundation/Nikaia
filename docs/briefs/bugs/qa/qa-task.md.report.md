Result: partial
Files: benches/perf.baseline crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/prover_passes.rs crates/nikaia-compiler/src/lowered/prover_state.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/prover_passes.nika crates/nikaia-compiler/src/prover_state.nika crates/nikaia-compiler/src/prover_walk.nika tests/compiler/tests/a_sink_chain_written_caller_first_is_followed_to_its_end.nika tests/compiler/tests/a_sink_chain_written_caller_first_is_followed_to_its_end.stderr tests/compiler/tests/a_sink_chain_written_caller_first_is_followed_to_its_end.stdout
Commit: A raw sink climbs a call chain without one walk per call level (check.gate and check.chain green again)
Body: since 725ebb8ac6 gate.nika's sinks took 5 collecting walks per program instead of 2. Each walk now publishes a function's sinks to the items after it, and skips the confirming walk when nothing read a list before its final value and no precondition exists (WALK_VERSION 13.2). check.gate's recorded digest follows gate.nika's line numbers (the same binary on origin/develop's gate.nika prints bb497b1b); no count changed.
Part: #4585
Pushed: local 658f095e75627437c5074fd4c1d93063140f8558
Tests: perfgate check.gate -1.45 %, check.chain -4.42 % (were +15.65, +1.04); brc.nikaia +2.16 % red; pre-push green (995 expectations); tests/compiler sink/process_run/outside green; it raw_sink + no_program_in_the_repository green; clippy green. New test pins equal output (also matches the old binary, a cost fix).
Gate: red perfgate brc.nikaia
Deviation: none
Found: none
Needs: owner decision on #4592 (brc.nikaia +2.16 % here; the same container gap shows on origin/develop 894bf892a, so no commit of this batch is the cause)
Changelog: none
Issue: complete
Comment: #4585 check.gate and check.chain are green on the bug lane: the cost was one extra collecting walk per call level of a raw sink (725ebb8ac6), and check.gate's digest moved only with gate.nika's line numbers; brc.nikaia waits for #4592.
Friction: `cargo test -p nikaia` overwrites target/fast/nikaia with a binary that costs about 4 % (check.gate) and 7 % (check.chain) more instructions, so a perfgate run after it reads red until `cargo build --profile fast -p nikaia`.
Disk freed: none (34G free, target/nikaia-project-tests 3.9G)
Reviewed: ad8d76ac4cce0e226363ea950ef81b415766d08fe6bb3f1c9d38248b80e71698
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
