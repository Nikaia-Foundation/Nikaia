1. **Most cost:** settling soundness of "a write that only moves the list's own values" (stale, shadowed and rebound names, frames, type rules), plus the wrong proof met on the way (step 1). In wall time, the build and `lower-std` cycles and clippy with pre-push (over 10 minutes together).
2. **Looked up:** the entry format of `BoundsChanged.elements` (`list|at|.fields`), who reads it (walk, frame, rules), how `.bounds` files are blessed, and D2, D7, D11, D12 of ADR-prover-found-facts-v1.
3. **Checks:** probe matrix, table comparison over all `.bounds` tests, 14 test filters, `it` bounds tests, clippy, fmt, unproved, pre-push. Wasted: my first negative matrix (its control was unproved too), one clippy run whose error `head` cut off, and one `scripts/warnings.nika` run that timed out at 200 s beside the other checks.
4. **One change:** `builder.md` should say that a negative probe counts only beside a control that is proved, and that clippy is filtered with `grep -E '^error|: error|Finished'`, never `head`.
5. **Issue lacked:**
   - `complete` for its rules: probe, expected result and *Done when* were right.
   - `knowledge: Ledger and bounds proofs | An entry of BoundsChanged.elements is list|at|.fields, where at is empty (any element), [] (inner write), + (inner only grows), * (every element) or = (values only move within the list).`
6. **Traps:**
   - `Fact: Core | Filter clippy with grep -E '^error|: error|Finished', since its warnings come first and a head hides the error.`
   - `Fact: Ledger and bounds proofs | An older binary can answer check --bounds from walks a newer one kept after a y step of WALK_VERSION, so rename the probe's fields before comparing old with new.`
   - `Fact: Ledger and bounds proofs | A must-stay-checked probe proves nothing unless the same program without the foreign write is proved.`
7. **Same area next:**
   - `Fact: Ledger and bounds proofs | What a loop body changes is changed_in_block (bounds_walk.nika), a callee's frame is frame_of_body (bounds_frame.nika), type rules at a call are rules_at_call (bounds_rules.nika), element claims are derived_element_claims (bounds_derived.nika).`
   - `Fact: Ledger and bounds proofs | Measure with target/fast/nikaia check --bounds FILE; a_list_lent_mut_keeps_what_is_known_of_its_elements proves 20 of 22 indexes, 12 before (2026-12-27, fedf1e0d).`
   - `Fact: Ledger and bounds proofs | The unproved ledger of crates/nikaia-compiler/src stands at index 965, overflow 953, division 3 (2026-12-27, fedf1e0d).`
