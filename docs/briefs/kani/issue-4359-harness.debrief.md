1. **Most time:** waiting on Kani runs. The fails-before run on the old binary took 7m25s, the two runs on the new binary 1m19s and 3m16s, and clippy ran on top. Turns were few, and the decision comment had already settled the design.
2. **Looked up:** where the harness is written (`emit_kani_harness`, `kani_contract`) and how a claim is spelled (`emit_kani_claim` binds parameter names, `(*result as i128)`). I also had to find that `kani_contracted` alone feeds the `stub_verified` list, and which tests print harness text and so need re-recording. The decision comment named the functions but not the tests that print the harness.
3. **Checks run:**
   - one `lower-std`/build cycle, which reached its fixpoint the first time
   - a probe of the `nikaia lower --kani` output
   - a `--bless` of 3 tests and a filtered run of 19 tests
   - Kani on 8 programs
   - Kani fails-before on the old binary
   - fmt, clippy and pre-push

   Nothing was wasted. The fails-before Kani run was the costliest, and only the cap kept it safe.
4. **Brief change:** for Kani-mode work, name the tests whose `.stdout` holds emitted harness text, and say that `tools/kani.nika -- NAME` is the proof command while `nikaia test` checks only the program's output.
5. **What the issue lacked:**
   - `rules-gap`: the decision comment did not say whether the function's own `#[cfg_attr(kani, kani::requires/ensures)]` attributes stay; I kept them.
   - `knowledge: Core | tools/kani.nika -- NAME takes 1–8 minutes a program on this machine, and nikaia test alone never runs cargo kani.`
6. Facts:
   - `Fact: Core | Under --kani, kani_contract's second return value decides both proof_for_contract and membership in kani_contracted, which alone feeds EmitOut::kani_stubs.`
   - `Fact: Core | A compiler .nika change makes lower-std rewrite crates/nikaia-compiler/src/nikaia.proofs as well; commit it with the change.`
7. Facts for the Kani work area:
   - `Fact: Kani | Key files: crates/nikaia-compiler/src/emit_function.nika (kani_contract, emit_kani_harness, emit_kani_claim), emit_out.nika kani_stubs, tools/kani.nika; prove with nikaia run tools/kani.nika -- NAME.`
   - `Fact: Kani | a_map_lookup_is_verified_by_kani proves under the 7812500 KiB cap; 3 programs took 1m19s wall (2026-12-20, 59a88986); on 4ad4a2298 it was refused after 7m25s.`
   - `Fact: Kani | 5 programs (a_contract_that_frees…, kani_mode_leaves_out…, kani_mode_writes_the_frame, a_map_read_unwinds…, kani_driver_names_a_refusal) took 3m16s wall in one run (2026-12-20, working tree that became 59a88986).`
