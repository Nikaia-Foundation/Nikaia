1. **What cost the most:** two rounds of build and count on 4-7 byte keys. In v1 the prover left two reads checked. In v2 LLVM turned the selects back into a branch. After that, finding where the +18 Ir in v3 came from took per-line callgrind diffs, which meant writing two scripts by hand, `topbcm.py` and `agg.py`.
2. **What I had to look up:** ADR-320 D13 (no read past a key's end, so no masked 16-byte read like `fast.nika`'s). ADR-316 §5 (rustc-hash's values are not pinned). That programs build against the workspace std source, so `lower-std` plus the old binary tests a std change. How `brc.nika` configures its counted builds.
3. **Checks run:** base and new counts (optimized, 16 units) and the safe-mode count; the new test in both settings; pre-push; the commit dry run. Wasted: the `nikaia fmt` run on `runtime/hash.nika`, which rewrote the whole file, and the v1 build, whose checked reads the prover output would have shown without a count.
4. **One change that would have saved the most:** have the issue's author check the Done-when against the split first. A target of 0.7 is below 1.126 − 0.394, so it was unreachable from the start, and the run could have stopped after step 1 with a decision question.
5. **What the issue lacked:**
   - `broke I5`: the 0.7 and "no more instructions" figures come from no reference run that shows both can hold.
   - `broke I1`: it does not name ADR-320 D13, which rules out the cheap form.
   - `knowledge: Core | callgrind's branch simulator is layout-sensitive`: moving code shifted the digit-parse mispredictions from 0.26 to 0.68, so one build at one unit count is noise for a ±0.1 target.
6. **Traps for the next builder:**
   - `Fact: Lowering | LLVM turns a select on a loaded value into a branch again inside the hot loop (an if-expression over u64 words became a jb), and Nikaia has no select_unpredictable; only arithmetic such as min stays a cmov.`
   - `Fact: Core | runtime/hash.nika is not in fmt style; nikaia fmt rewrites about 1600 lines, so format it by hand.`
   - `Fact: Lowering | an if-expression read offset is left checked by the prover, but (len - 4).min(4) and len - 4 - second are proven.`
7. **For the next builder in this area:**
   - `Fact: brc bench | measure with examples/1brc.nika built at codegen-units=16, debug=1, then valgrind --tool=callgrind --branch-sim=yes on 1M rows, Bcm+Bim per row; base at 32e92fdbd: 175.20 Ir, 1.126 mispredictions (optimized), 2026-12-06.`
   - `Fact: brc bench | split at 32e92fdbd (2026-12-06): text_words len>=8 0.394, num/mod.rs:959 digit parse 0.261, winnow find.rs:158 0.117, simdutf8 0.094, len>16 0.092, brc.rs min/max 0.063.`
   - `Fact: brc bench | branch-free 4-16 bytes with four u32 reads (scratchpad quarter_words.patch, 2026-12-06): 193.72 Ir, 1.273 optimized; 195.75 Ir, 0.708 safe.`
