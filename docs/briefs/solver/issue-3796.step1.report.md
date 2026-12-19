Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/check_walks.rs crates/nikaia-compiler/src/lowered/emit_seeds.rs crates/nikaia-compiler/src/lowered/maps.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_length_kept_across_a_growing_call_in_a_loop_is_never_negative.nika tests/compiler/tests/a_length_kept_across_a_growing_call_in_a_loop_is_never_negative.stdout tests/compiler/tests/a_length_kept_across_a_growing_call_in_a_loop_is_never_negative.bounds
Commit: The prover keeps an old length never negative across a call that only grows its list
Changelog: A call that only grows a list keeps what held of the list's old length together with that length's floor of 0 (ADR-prover-found-facts-v1 D16), so `let before = xs.len()`, a growing call, then `xs.len() - before` or `before - k` is proved inside a loop too.
Part: #3796
Reviewed: 9c7df26d1c17d608a17718f9ec776f8e072870f068f12992c6b2a25d274e2be6
Pushed: local 50d4cd34b04a74735fbd50be2c38dc7852f6d078
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
