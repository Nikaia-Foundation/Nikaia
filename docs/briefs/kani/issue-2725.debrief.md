1. **Most turns:** an unweakened `pick` that Kani reported as failing. It turned out the test runner had reused the weakened run's kani-target build. Before I found that, I spent about 6 turns rebuilding the contract in scratch crates. Next came the weaken semantics, three build cycles: dropping one `requires` changes nothing, because a derived claim repeats it; dropping all leaves `pick` with no contract, which `stub_verified` refuses; `requires(true)` works. Third, finding a claim the translator cannot write, so the test shows `// no contract:`.
2. **Looked up:** the prover's published ensures reach the emitter only through `published_contracts`, since the emitter's `own_contracts` lacks them at lowering time. Also: `EmitContractsProven` is also built in Rust, `nikaia test --bless` exists, and which Kani forms crash on 0.68.
3. **Checks run:** build cycles, the `kani_mode` text tests with `--both-settings`, `test --kani` on the contract test, a scratch project for the inner programs, the old binary, clippy, the lower-std fixpoint, pre-push. Pre-push skipped nearly everything because nothing was staged. Wasted: the kc/kg scratch reproductions, caused by the stale build. The unit-test filter `--lib emit` ran 0 tests.
4. **One change:** builder.md should say that `nikaia test --kani` with a changed env var needs the test place's `kani-target` deleted first.
5. **Issue lacked:**
   - `wrong I7`: it assumed `kani::modifies`/`loop_modifies` work on Kani 0.68. They crash Kani or run CBMC out of memory on a `&mut Vec`.
   - `rules-gap`: item 4 asks for a `.stderr` of a nested cargo kani run, which no test program can produce.
   - `knowledge: Lowering | the ledger's ensures reach the emitter only via published_contracts in emit_contracts.nika; own_contracts lacks them at lowering time.`
6. Traps for the next builder:
   - `Fact: Core | nikaia test --kani reuses a kani-target built under another env (NIKAIA_KANI_WEAKEN); delete <test-place>/project/target/nikaia/build/kani-target before trusting a verdict.`
   - `Fact: Lowering | kani::stub_verified(g) refuses a g with no contract, and proof_for_contract on a fn writing through &mut with no modifies is refused or runs CBMC out of memory (Kani 0.68).`
7. Kani mode, for the next builder in this area:
   - `Fact: Kani mode | harness and contract: emit_function.nika (kani_contract, kani_all_proved, emit_kani_harness), stubs: emit_out.nika kani_stubs; tests: tests/compiler/tests/kani_mode_*.nika and a_contract_harness_is_verified_by_kani.nika (2026-12-19, 6ddd259b).`
   - `Fact: Kani mode | the a_contract_harness_is_verified_by_kani --kani run verified 3 harnesses in about 1 s, Kani 0.68 (2026-12-19, 6ddd259b).`
