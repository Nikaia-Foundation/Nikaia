1. **Most turns:** finding why each unit's proof question differed. The old binary's `NIKAIA_PROVER_COUNTS` printed only zeros for bounds walks. I needed three debug builds: digests, then a per-ledger dump, then a dump split by unit. The second cause (config defaults) only showed up after the first was fixed.
2. **Looked up:**
   - the order of passes in `ledger_infer_package`;
   - what `question_of` and `ledger_digest` hash;
   - `with_test_contracts`;
   - that the walk reads option defaults (`bm_read_params`);
   - that a trait signature change in `.nika` needs a bootstrap through `$NIKAIA_OLD lower-std`.
3. **Checks run:** the lower-std cycle and fixpoint, the new test (both settings, plus once against the unfixed order), `it -- prove_loops`, `contracts::panics` unit tests (0 matched, wasted), clippy, fmt, pre-push. The first dump build was half wasted: I grouped its lines by range, and the grouping was misleading.
4. **One change:** builder.md could tell builders to give a debug dump a tag naming the unit and the ledger index from the start, instead of slicing by line ranges.
5. **What the issue lacked:**
   - The supervisor decision says "check again after infer_throws", but the panics proof runs before throws, so that order can't give one proof → `wrong I7` (the decision's mechanism).
   - No count that shows a re-proof → `knowledge: Ledger and bounds proofs | NIKAIA_PROVER_COUNTS did not count bounds walks; "units walked through loops" now does`.
   - The second cause (config defaults) → `rules-gap` (no rule asks an issue to list every field that differs between the two questions).
6. **Traps:**
   - Fact: Ledger and bounds proofs | `ledger_evaluate_defaults` runs after `infer_panics`, so a unit with a computed config default can never match the ledger's proof question.
   - Fact: Lowering | changing a `LedgerInferHost` method's signature needs `$NIKAIA_OLD lower-std`, then the build, then `lower-std` again.
7. **Next builder in this area:**
   - Fact: Ledger and bounds proofs | key files: `bounds.rs` (`proven_for_lowering`, `proven_taken`, `question_of`, `ledger_digest`), `contracts/panics.rs` `infer`, `ledger_items.nika` `ledger_infer_package`.
   - Fact: Ledger and bounds proofs | measure: `cd benches/lowering && NIKAIA_PROVER_COUNTS=1 nikaia lower --no-cache -o X src/main.nika`; the last clause is units walked: 3 at 5e814c1e (2026-12-14), 4 before it, goal 2.
   - Fact: Ledger and bounds proofs | callgrind of benches/lowering before 5e814c1e (2026-12-14): 7.41 G Ir total, of which 1.07 G is the lowering's second proof and 0.52 G is `checked_units`.
