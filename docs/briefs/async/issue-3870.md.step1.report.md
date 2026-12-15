Result: done
Files: crates/nikaia-compiler/src/prove_terms.nika crates/nikaia-compiler/src/prover_scope.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/prove_terms.rs crates/nikaia-compiler/src/lowered/prover_scope.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_null_comparison_the_prover_reads_is_proved.nika tests/compiler/tests/a_null_comparison_the_prover_reads_is_proved.stdout tests/compiler/tests/a_null_comparison_that_may_fail_is_refused.nika tests/compiler/tests/a_null_comparison_that_may_fail_is_refused.stderr tests/compiler/tests/a_sized_iterator_proves_a_computed_optional.nika tests/compiler/tests/a_sized_iterator_proves_a_computed_optional.stdout
Commit: prover: read a comparison with null of an optional let
Part: #3870
Changelog: The prover reads `x == null` and `x != null` of an optional `let` bound from `null`, a whole number, another followed optional or an `if` of them, and past an `if` on it; a `sized` `next` handing back a computed optional proves its claims (#3870).
Reviewed: 5e16495c830821f5cb7ffd38242d29f9e52c62758ddb4af5b0be49fc084173f4
Pushed: local 01b694a5e6e3c4e038bc12d1b34fd86d69b1b4c6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
