1. **Most cost:** step 3. I took scratch Kani runs of about 50 s each, at HEAD, with only CURRENT and QUICK reset, and with 59fb2ee4c reverted, to chase 4 `__rust_dealloc` failures that no longer appear. After that came the step-4 test: two shapes, one with an assert only and one with a push, got no contract or harness, and that showed only as `proved: 0 harnesses`.
2. **Looked up:**
   - Where the generated kani-crate lives (`~/.cache/nikaia/test-places/.../kani-crate`).
   - The `cargo kani -Z function-contracts -Z loop-contracts -Z stubbing` flags.
   - Which task-block statics are thread-locals (lib.rs: CURRENT, SPARE, TALLY, QUICK; classes.rs: HEAP, OWNER).
   - That `kani_contract` writes a contract only when requires or ensures survive the prover.
3. **Checks:**
   - Useful: scratch Kani runs of g2 and the #4209 probe, the lower-std cycle, the three blessed Kani expectations, `kani_mode_off` with both settings, `tools/kani.nika` on three programs, task-block cargo test and clippy, and pre-push.
   - Wasted: the reverted-refilter run, the reset-only-two-locals run, and two test shapes that drew 0 harnesses.
   - Not run: Miri, because `cargo-miri` is missing.
4. **One change:** the brief should say "check that the step-4 test draws ≥1 harness (`nikaia lower --kani` shows `proof_for_contract`) before writing the test", and give a shape known to get a contract.
5. **What the issue lacked:**
   - `wrong I7`: step 3's `__rust_dealloc` failures do not reproduce at e65a47c77 (2026-12-20); amendment 3 probably removed them, unchecked.
   - `knowledge: Core` | A Nikaia function gets a Kani contract harness only when a requires or ensures survives the prover; an assert whose callers prove it, or a body that pushes onto a local list, yields none, and nothing says it was skipped.
   - `broke I5`: the issue gave no reference command to rerun the #4209 probe under `proof_for_contract`; I rebuilt its harness by hand.
6. **Traps:**
   - `Fact: Core | A Kani test must be checked with \`nikaia lower --kani\` for a \`proof_for_contract\` line before it is written; "proved: 0 harnesses" is no failure in tools/kani.nika.`
   - `Fact: Core | cargo-miri is not installed on the nightly toolchain, so task-block's Miri step cannot run locally.`
   - `Fact: Core | pre-push expectations are red at e65a47c77 on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it (2026-12-20), independent of any change.`
7. **Kani work area:**
   - `Fact: Kani | Key files: emit_function.nika emit_kani_harness/kani_contract, tools/kani.nika, task-block lib.rs kani_thread_start (6d0efe89).`
   - `Fact: Kani | Measure: target/fast/nikaia run tools/kani.nika -- NAME; scratch: copy kani-crate, cargo kani -Z function-contracts -Z loop-contracts -Z stubbing --harness X.`
   - `Fact: Kani | 2026-12-20 at e65a47c77 + thread start entry: #4209 probe with any_vec 0/3119 failed (1.35 s verify, 52 s total), g2 0/2984 failed (21.3 s verify).`
