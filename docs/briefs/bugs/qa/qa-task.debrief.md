1. **Most costly:** waiting on builds. Raising `WALK_VERSION` makes `lower-std` re-prove `std` (over 10 minutes), and `pre-push` with compiler sources staged took about as long.
2. **Lookups:** where the perf gate takes its output digest (stdout only), how `prover_passes` decides to walk again, and who reads `known_sinks`.
3. **Checks:** the useful ones were the old against new `gate.nika` digest, callgrind, the pass counts, the `sink` tests and `pre-push`. Wasted was one perfgate run on the binary `cargo test` had overwritten.
4. **One change:** `builder.md`'s cycle should say to run `cargo build` again after any `cargo test -p nikaia`, before measuring.
5. What the order (`qa-input.txt` and the QA template) lacked:
   - `rules-gap`: it did not name the open issues matching the red rows (#4585, #4592).
   - `knowledge: Ledger and bounds proofs | A perfgate compile row's digest is over stdout only, so a line-number change in the checked script alone changes it.`
6. `Fact: Core | cargo test -p nikaia overwrites target/fast/nikaia with a binary that costs more instructions, so run cargo build --profile fast -p nikaia before perfgate or callgrind.`
7. Figures and files for proof-walk cost:
   - `Fact: Ledger and bounds proofs | check.gate and check.chain at 3e2a4dc8 are 2,094,495,430 (-1.45 %) and 1,097,789,000 (-4.42 %) by perfgate.nika --only check.gate,check.chain (2026-12-22).`
   - `Fact: Ledger and bounds proofs | prover_passes.nika walks every body again until preconditions, unwritten checks and sinks settle; count the prover_bodies calls with callgrind_annotate --tree=calling (gate.nika: 12 before the fix, 8 after its first half, commit 3e2a4dc8, 2026-12-22).`
   - `Fact: CI and caches | brc.nikaia is +2.16 % in this container at 3e2a4dc8 (32,936,096 against 32,240,962, 2026-12-22); #4592 holds the owner question.`
