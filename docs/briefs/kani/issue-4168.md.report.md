Result: done
Files: crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/emit_function.nika crates/nikaia-compiler/src/emit_state.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/emit_function.rs crates/nikaia-compiler/src/lowered/emit_state.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/kani_driver_names_a_refusal.stdout tests/compiler/tests/kani_mode_off_writes_the_same_rust.nika tests/compiler/tests/kani_mode_runs_a_contracted_loop_in_a_closure.nika tests/compiler/tests/kani_mode_runs_a_contracted_loop_in_a_closure.stdout
Commit: Kani mode: a contracted loop runs in a closure that hands its changed locals back
Body: The walk now adds a `changes: NAMES` line to a loop's kani_loops text: the roots of its BoundsChanged values, lengths, parts and elements, not counting a for's bindings. The emitter (emit_stmt kani_loop) tracks each `let mut` local in EmitWalk.kani_lets and wraps the loop as `(a, b) = (|| { let mut a = a; let mut b = b; #[invariant] LOOP (a, b) })();` only when every changed root is a `let mut` local declared before the loop (a name declared inside the body is skipped; a parameter or a plain `let` keeps the plain form) and the loop's text has no return, `?`, await, yield or labelled break/continue. Every other loop keeps today's form. WALK_VERSION 8.1 -> 9.0: a walk kept from before has no `changes:` line and would silently give the plain form.
Fixes: #4168
Tests: cargo kani 0.68.0 via `nikaia test --kani` on a scratch package with the #4029 `mapped` (BTreeMap plus counted loop) as tests/mapped.nika: `tools/kani.nika -- --project . mapped` gives `mapped: proved: 1 harness`; with NIKAIA_KANI_WEAKEN=mapped it FAILS `Check invariant after step for loop mapped::{closure#0}.0`. New kani_mode_runs_a_contracted_loop_in_a_closure (closure form for mapped and for a while loop with a body-local `let mut`; plain form for a loop with `return` and for one that pushes to a `mut` param) passes --both-settings, and fails on the old binary. Every `kani` and `_kani` test (14 + 4) passes; kani_driver_names_a_refusal re-blessed (its refused loop is now `positives::{closure#0}.0`); kani_mode_off_writes_the_same_rust (D1, plain `lower` byte-identical) passes; clippy clean; pre-push green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Kani mode: a loop with a loop invariant now runs in a closure that takes its changed `let mut` locals and hands them back, so cargo kani verifies loops in functions that also call a BTreeMap (CBMC 6.11 used to run out of memory on them, #4029); plain `lower` output is unchanged.
Issue: complete
Owner: none
Comment: #4029 The closure form of #4168 makes the probe `mapped` verify under cargo kani 0.68.0 (`proved: 1 harness`), and a weakened invariant fails `mapped::{closure#0}.0`.
Friction: none
Disk freed: none (cache 578M, / 36G free, no new entry over 100 MB)
Reviewed: 7b9df9d52f1c0ff1046beba41ba61589d4163ef7b6d14c98b4441cb1808319dd
Pushed: local 65dc3c46951e2e2483afe4ef94487fa153735d4e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
