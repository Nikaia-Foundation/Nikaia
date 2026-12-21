Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/kani_mode_moves_a_kept_stream_into_the_chain_over_it.nika tests/compiler/tests/kani_mode_moves_a_kept_stream_into_the_chain_over_it.stdout tests/compiler/tests/a_chain_over_a_kept_chain_of_lines_is_built_by_kani.nika tests/compiler/tests/a_chain_over_a_kept_chain_of_lines_is_built_by_kani.stdout
Commit: Kani mode moves a kept stream into the chain over it instead of an async closure puller (ADR-proof-kani-v1 D1 amendment 1)
Fixes: #4468
Tests: new kani_mode_moves_a_kept_stream_into_the_chain_over_it (--both-settings ok; FAILED on the unfixed binary f24e83a3fa91 with "kani mode, an async closure: true"), a_chain_over_a_kept_chain_of_lines_is_built_by_kani and kani_mode_writes_an_async_closure_as_a_closure_returning_an_async_block ok; standalone crate with the generated chain block under cargo kani 0.68: the old async-closure puller panics FIXME(async_closures), the new one compiles through codegen to CBMC; lower-std fixpoint clean; clippy, fmt clean
Gate: green
Deviation: the chain pulls through a sync HRTB closure `|__nikaia_kept| Box::pin(__nikaia_kept.next())` (bound `P0: for<'p> FnMut(&'p mut G0) -> Pin<Box<dyn Future<Output = ...> + 'p>>`): the stream's type is an unnameable local struct with only an inherent `next`, so the chain cannot call `.next()` on G0 directly; a kept paused chain (over 2) gets the same pull
Found: none
Needs: none
Changelog: Kani mode: a chain over a stream or a kept chain holds it by value and pulls it in its own step, so kani-compiler 0.68 no longer meets an async closure there; the plain Rust is unchanged
Issue: meets I1-I13; Done when's "Kani crate compiles" can only be shown on a standalone crate: a nikaia test --kani program has no harness reaching the chain (0 harnesses), and a hand block_on harness over the full crate ICEs in kani intrinsics.rs:243 (I32 assertion) on old and new alike
Friction: whole-crate Kani codegen of a nikaia program ICEs at kani-compiler intrinsics.rs:243 `matches!(output.kind(), RigidTy::Int(IntTy::I32))` with a block_on(__nikaia_main()) harness, old and new binary alike
Reviewed: 62c8b18bb72f40ae9044122797caf060957f4081eb7bd0aef3fcce16dbf9cc75
Pushed: local 30d37d28a67e04c95e8e93124d3d42ae46d5bbab
Disk freed: scratch kani targets removed; target/nikaia-project-tests 926M, / 20G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
