1. **Most time:** the cycle. The first `lower-std` with the old binary re-proved `ledger_items.nika` for several minutes. My own test slips cost three test runs: a `:` inside an f-string hole, then an option written after `,` where it belongs after `;`.
2. **Looked up:** that the defect shows only as repeated proof walks, which `NIKAIA_WORK_LOG` counts, and how `proven_taken`/`question_of` in `bounds.rs` compare questions. Also that option defaults reach the prover only through `ensures_each`, a std-only contract, so no user program can see the empty default in its output. The brief could have said all three.
3. **Checks:** the work-log probe before and after; the `benches/lowering` walk count before and after; the new test on both binaries; the fixpoint `lower-std`; pre-push; clippy. Clippy was red on an unchanged `runtime/lowered/table.rs`, so it told me nothing about my change. Running the test on the old binary only confirmed it cannot fail there.
4. **Change to the brief:** for a cost-only defect (a proof reuse miss, a second walk), name `NIKAIA_WORK_LOG` as the fails-before check. A `tests/compiler` program then cannot fail before, and Done when should accept the work-log figure.
5. **What the issue lacked:**
   - `broke I5`: there was no probe, only "one unit of benches/lowering" and no snippet. A small computed-default probe reproduces it.
   - `rules-gap`: Done when asks for a test that fails before the fix, but a defect that changes only prover work has no such test kind.
   - `knowledge: Ledger and bounds proofs | a ledger/lowering question_of mismatch shows only as an extra WORK line in NIKAIA_WORK_LOG, never in program output.`
6. **Traps:**
   - `Fact: Probes | Inside an f-string hole, ':' starts the format spec, so a call with a named option in a hole is a parse error; bind the call with a let first.`
   - `Fact: Probes | A call passes options after ';', as in f(xs; limit: 9), not after ','.`
   - `Fact: Core | cargo clippy --all-targets is red on HEAD in runtime/lowered/table.rs (needless deref, lines 191, 322, 565), as of 2026-12-14 at 501a2d443.`
7. **For the next builder in Ledger and bounds proofs:**
   - `Fact: Ledger and bounds proofs | Whether the lowering reused the ledger's proof shows as the count of WORK lines per file in NIKAIA_WORK_LOG=F NIKAIA_NO_CACHE=1 nikaia run: 2 means it was reused, 3 means it walked again (bounds.rs proven_taken).`
   - `Fact: Ledger and bounds proofs | A copy of benches/lowering built with NIKAIA_WORK_LOG went from 3 lines, 3632 walks and 6651 asks (501a2d443) to 2 lines, 2422 walks and 4434 asks (c0268e01), on 2026-12-14.`
   - `Fact: Ledger and bounds proofs | The column order of the ledger is set in ledger_items.nika ledger_infer_package; anything the panics proof reads must be written before host.infer_panics.`
