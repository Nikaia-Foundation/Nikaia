Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/kani_mode_spells_a_scaled_loop_by_its_turns.nika tests/compiler/tests/kani_mode_spells_a_scaled_loop_by_its_turns.stdout
Commit: Kani mode: a scaled loop's bound spelled with its power of the turns, not the closed constant
Body: By the supervisor's decision on #4039 (ADR-proof-kani-v1 D2/D4/D5, ADR-prover-loops-v1 D13). bounding_scaled_bounds (bounds_walk.nika) now also records each closed upper bound of a name scaled by a > 1; BoundsKaniNames.scaled carries them to bounding_kani_loop, which leaves those facts out and appends bounding_kani_scaled's form last (after the turn bounds, so the shift is bounded): for a = 2^p, b >= 0, `x + c <= (on_entry(x) + c) << (p * turns)`, c = ceil(b / (a - 1)) (each path ends at most a*x + b, so end + c <= a*(x + c)), turns the while's step-1 counter growth or the for's kani::index; any other factor or no turn spelling unwinds the loop with `unwound: no inductive spelling of the bound of x, scaled by a a turn`. Output without --kani is unchanged. WALK_VERSION 3.3 -> 4.0 (a kept walk may hold the refuted invariant). Probe: the issue's grow now gets `... && ((cap as i128) <= ((on_entry(cap) as i128) << ((tries as i128) - (on_entry(tries) as i128))))`.
Fixes: #4039
Tests: nikaia test --kani --project tests/compiler --filter a_counted_loop: 3 passed (affine and grow_for harnesses verified; was 2 failures "Check invariant after step"); new kani_mode_spells_a_scaled_loop_by_its_turns failed on $NIKAIA_OLD, passes now; --both-settings --filter kani_mode 5 ok, --filter scaled 3 ok; clippy -p nikaia-compiler green; pre-push green (expectations 929, walk-version); grow, grow4 (4*cap+5), grow_for, affine with the emitted invariants verified SUCCESSFUL by cargo kani in a standalone crate with hand harnesses, and grow with the shifted bound dropped (what NIKAIA_KANI_WEAKEN=grow emits) FAILED "attempt to multiply with overflow"
Gate: green
Deviation: grow and grow_from get no harness since #4038 (`// no harness: grow: proved from its callers`), so `nikaia test --kani` checks only affine and grow_for there; grow's invariant and its weakened form were checked by cargo kani on a standalone crate, and grow_from (factor 3) is left without an invariant, its unwound reason shown only where a harness exists
Found: none
Needs: none
Changelog: Kani mode hands a loop that scales a value by a power of two each turn its bound as `x + c <= (on_entry(x) + c) << turns` instead of the closed constant Kani refuted after a step, and unwinds one scaled by any other factor (#4039).
Issue: complete
Friction: nikaia fmt of bounds_walk.nika rewrote about 300 untouched lines (the `&& ... {` continuation bodies dedented one tab), so the file is not in the current fmt's style; only my lines were committed, in the file's style
Disk freed: target/nikaia-project-tests 566M kept, 46G free; scratch Kani crate target removed
Reviewed: fc8fc714a069bb2dd80ca826727839c4283554ac76225c44739d62f74dd71997
Pushed: local 0d9d908e3095147a477f9ec9902fde4b496078ba
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Supervisor: 2026-12-18: auto-accepted (Result/Deviation as written)
