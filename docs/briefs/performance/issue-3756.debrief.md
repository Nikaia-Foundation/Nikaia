1. **Most time:** reproducing the instance. First I tried `nikaia check --bounds` on the package (about 1 minute, and it showed no difference). Then two `lower-std` runs on a sysroot copy took 8 minutes cold and 2 minutes warm.
2. **Looked up:** how `bp_pre_walks` adopts a walk from the book (`proofs_answers.nika`, `proofs_trace_adopted`), and which book `lower-std` writes (`sysroot.rs` `lower_package`, `writes`). I also read ADR-prover-loops-v1 D17 and ADR-270 D22/D23, and `modules.rs` dropping `Item::Test`. The brief could have named D17 and the book's writer.
3. **Checks:**
   - Useful: the env-gated trace in the lowered `bounds_walk.rs` (two builds), and the with/without `lower-std` pair.
   - Wasted: the two `check --bounds` runs. That path drops tests and opens no book, so it could never show the cost.
4. **Change to builder.md:** "Measure a ledger or `lower-std` cost with `lower-std --sysroot` on a copy; `check` opens no book and drops test blocks."
5. **What the issue lacked:**
   - wrong I7: the issue blames added returns rounds. The rounds are 5 with or without the test; a second walk with search runs because the book does not hold the trace.
   - broke I7: the cause was not marked `suspected` and named no check that would settle it (count the `bounds_returns` calls, not only the rounds).
   - knowledge: Ledger and bounds proofs | logic's `nikaia.proofs` is written only by `nikaia build`, which drops tests, while `lower-std` proves files with tests (D17) and never writes a dependency's book.
6. **Traps:**
   - Fact: Measuring | `nikaia check --bounds` on a package drops `test` blocks and opens no `nikaia.proofs`, so a cost that depends on tests or on the book shows only under `lower-std --sysroot COPY/crates`.
   - Fact: Prover | `bp_pre_walks` runs `bounds_returns` twice when the book-alone walk's trace is not in the book, so a doubled time with equal round counts means a missed trace, not more rounds.
7. **For the next builder in Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | measure with `git archive HEAD crates packages Cargo.toml Cargo.lock | tar -x -C COPY; NIKAIA_CACHE_DIR=C NIKAIA_LOWER_TIMES=1 nikaia lower-std --sysroot COPY/crates`; the second `ledger panics ended` line is logic's.
   - Fact: Ledger and bounds proofs | logic `ledger panics` took 99.9 s with the test of 3c7ca917 and 53.7 s without (2026-12-14, 376895acd, 4 cores; 7m53 cold, 2m13 warm).
   - Fact: Ledger and bounds proofs | at 376895acd, the bounds of logic's whole-program walk are 1126 from the book alone and 1199 after search with the test, and 1199 from the book alone without it (2026-12-14).
