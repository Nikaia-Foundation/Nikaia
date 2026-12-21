1. **Most time:** the two `lower-std` cycles, each about 10+ minutes because I changed a `bounds_*.nika`. The second cycle was forced: pre-push turned `walk-version` red only at the end. Designing how the changed roots get from the walk to the emitter without new Rust (a `changes:` line in the `kani_loops` text) also took turns.
2. **Looked up:**
   - How to run cargo kani on lowered code. The answer was `nikaia test --kani` on a scratch package plus `tools/kani.nika` for the `proved: N harness` line.
   - `NIKAIA_KANI_WEAKEN`.
   - Where `kani_loop` and `bounding_kani_loop` live.
   - That `kani_loops` text passes through Rust unchanged.
   - The `WALK_VERSION` x/y rule.
3. **Checks:**
   - Ran: the probe `lower --kani`; `nikaia test --kani` normal and weakened; the new test, also on the old binary; all `kani`/`_kani` tests; clippy; pre-push (twice).
   - Wasted: the first pre-push. It came before the version raise, so a third full cycle was spent.
   - Wasted: a `--nocapture` attempt (`nikaia test` has no such flag).
4. **Change that would save most:** builder.md should say "a change to `bounds_walk.nika` or `bounds_*.nika` raises `WALK_VERSION` in `bounds_proven.nika`; do it before the first cycle". That would have saved one 10-minute cycle.
5. **What the issue lacked:**
   - `broke I5`: it names "the #4029 probe verifies under cargo kani" but gives no command. The command that works is `nikaia test --kani --project P` plus `nikaia run tools/kani.nika -- --project P NAME`.
   - `knowledge: Kani mode | NIKAIA_KANI_WEAKEN=f drops f's last invariant fact, so a weakened run needs no hand edit.`
   - `rules-gap`: the issue did not warn that `kani_driver_names_a_refusal.stdout` names the loop and changes to `positives::{closure#0}.0`.
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | A change to a bounds_walk/bounds_* .nika turns pre-push walk-version red until WALK_VERSION in bounds_proven.nika is raised (x when a kept walk would give different output), so raise it before the first cycle.`
   - `Fact: Kani mode | Verify a Kani-mode loop on a scratch package (nikaia.toml, src/main.nika, tests/NAME.nika plus .stdout) with nikaia run tools/kani.nika -- --project . NAME, which prints NAME: proved: N harness.`
7. **First needs in this area:**
   - `Fact: Kani mode | Loop emission: emit_stmt.nika kani_loop / emit_kani_handed / emit_kani_closable; walk side: bounds_walk.nika bounding_kani_loop / bounds_kani_loop ("changes:" line); let-mut tracking: EmitWalk.kani_lets.`
   - `Fact: Kani mode | #4029 mapped (BTreeMap plus counted loop) in closure form: cargo kani 0.68.0 proved 1 harness in about 45 s; weakened it fails mapped::{closure#0}.0 (2026-12-19, commit 65dc3c46).`
