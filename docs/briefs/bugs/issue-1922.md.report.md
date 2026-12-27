Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/emit_core_reads.nika crates/nikaia-std/src/compiler/emit_keeps.nika crates/nikaia-std/src/compiler/tether.nika crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/emit_core_reads.rs crates/nikaia-std/src/compiler/lowered/emit_keeps.rs crates/nikaia-std/src/compiler/lowered/tether.rs tests/compiler/tests/a_view_of_a_call_kept_by_an_assignment_lives_in_the_frame_keep.nika tests/compiler/tests/a_view_of_a_call_kept_by_an_assignment_lives_in_the_frame_keep.stdout tests/compiler/tests/a_view_of_a_call_kept_past_its_block_lives_in_the_frame_keep.nika tests/compiler/tests/a_view_of_a_call_kept_past_its_block_lives_in_the_frame_keep.stdout tests/compiler/tests/a_view_of_a_call_field_kept_by_an_assignment_lives_in_the_frame_keep.nika tests/compiler/tests/a_view_of_a_call_field_kept_by_an_assignment_lives_in_the_frame_keep.stdout
Commit: A view of a call's result kept by an assignment, or past its block, goes into the frame's keep (ADR-tether-v1 D24)
Body: The emitter now holds a temporary receiver on an assignment the same way it does on a let. The buffer plan files each call it holds as a buffer of its own: a Source::Copy under held@<node>, found by held_receivers, which mirrors emit_core_hold_chain_base. When only locals of the body keep it past its block, it goes into the frame's keep, and emit_core_hold_base writes `let __nikaia_held_N = __keep_frame.put(call);`. In every other case it stays the block's hold. Source::Copy is reused so the Rust mirror in contracts/keep.rs needs no new variant (no new Rust). --tethers names it "the value a call hands back".
Fixes: #1922
Tests: the 3 new tests pass with --both-settings; all 3 failed with NK1343 on the unfixed compiler (3305b548dd49); the compiler-test filters held 15, keep 184, tether 6, copy 29, frame 6, view_of 47, call_result 6, split 10, trim 4 and hold 43 all pass; lower-std is at its fixpoint; cargo fmt and clippy -p nikaia-std are clean
Gate: green
Deviation: the held call reuses Source::Copy, filed under the key held@<node>, instead of a new Source variant; a new variant would need an arm in the Rust mirror crates/nikaia/src/contracts/keep.rs
Found: none
Needs: none
Changelog: Fixed: a view cut from a call's result and kept by an assignment (`c = make().split(" ").collect()`), or kept past the block of its `let`, no longer fails with NK1343; the result goes into the frame's keep (ADR-tether-v1 D24, #1922).
Issue: meets I1-I13: the probes and the cause it named were accurate
Owner: none
Comment: none
Friction: none
Disk freed: none removed (11G free); target/nikaia-project-tests 2.7G, no new cache entry over 100 MB
Reviewed: ae82d1bc2bbf78bc4e4e5ca019a29beb01f7cb7894b65de80b029883a4668819
Pushed: local d39798fe98c1ba1eb51a1fce4bbb42895e540f70
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
