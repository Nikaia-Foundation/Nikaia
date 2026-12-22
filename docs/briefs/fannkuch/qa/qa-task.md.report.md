Result: done
Files: crates/nikaia-compiler/src/check_simd.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_simd.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.unproved crates/nikaia-compiler/src/nikaia.proofs
Commit: unproved ledger: check_simd's lane-bound code and emit_stmt's short-copy width are guarded where their values arrive
Body: the fannkuch batch grew the ratchet (check_simd index 9 vs ledger 0, overflow 12 vs 9; emit_stmt overflow 11 vs 10). lanes_of_a_mut finds its binding with binding() and sets it through lanes_set (a proved loop) instead of self.scope[frame][slot]; count/bits/lanes guarded in check_simd_bytes, the shuffle check and check_simd_shuffle_names; changes_bound loop gets at > 0; emit_stmt_short_copy_width guards length and step. Ledger refreshed lower (index 1006, overflow 1004), lowered files re-lowered.
Pushed: local 4a9efdb2f493b611317c7756fa95e02a06e902c5
Tests: unproved.nika --check current; simd_lookup* 10 ok; a_short_copy_loop 1 ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: e0e8f660970ec5ef6ed0658428c792ae75f1e11d0474f3307766360ce501164a
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
