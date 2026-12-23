Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/nikaia.proofs tools/kani.nika tests/compiler/tests/a_checked_list_bound_to_another_name_or_extended_keeps_its_proof.nika tests/compiler/tests/a_checked_list_bound_to_another_name_or_extended_keeps_its_proof.stdin tests/compiler/tests/a_checked_list_bound_to_another_name_or_extended_keeps_its_proof.stdout
Commit: A checked list keeps its proof when bound to another name or extended by another checked list; tools/kani.nika checks its test names
Changelog: Fixed: NK1308 is no longer drawn for a list of checked program arguments that is bound to another name or extended by another such list (ADR-raw-sinks-1 D18)
Gate: green
Reviewed: 81c8fc4c3afa62c4dd471f9a6d1a016a99deb79368e29ed2c663c1efadce470f
Pushed: local 0fe770fae05844206de3ad651c83fa4763b08774
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
