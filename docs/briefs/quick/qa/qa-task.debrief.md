1. **Time:** finding a replacement question for the proofs-file probe. The twelve-number parity assert wrote many entries, so deleting the first one proved nothing. I also waited on a 1m42s clippy run.
2. **Lookups:** that the cheap tier writes no book entry (ADR-prover-graph-v1 D6), and that 902781a9 and e1c8d3c4 had already re-pointed the same probe twice.
3. **Checks:** `proofs_file::` and `range_spelling::`, the one logic test, clippy and pre-push. The first run with the twelve-number probe was wasted, since one build by hand would have shown the many entries.
4. **Brief change:** have the QA input list, for each failing test, the last commits that touched that test file.
5. **Issue gaps:** `knowledge: Core | A proofs-file test that deletes an entry needs a probe that writes exactly one, e.g. a two-number parity assert under an if.`
6. Traps:
   - `Fact: Core | range_spelling refuses a bare .. in any .nika for head, even where the inclusive range is meant; write 1..<n + 1.`
   - `Fact: Core | A question the cheap tier or a derived precondition settles writes no nikaia.proofs entry, so a prover change can turn tests/it/proofs_file.rs red.`
7. `Fact: none`
