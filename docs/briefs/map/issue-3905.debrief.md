1. **Most turns:** rebuilding the hashbrown side of `measure.nika`, since `switch.patch` was stale after #3587 (about 8 turns). Each `lower-std` after a `table.nika` change took 7.5 minutes, so I tried variants by editing the lowered Rust in the measuring copy only. Chasing naive's `str::lines()` `bcmp` across variants took about 6 turns.
2. **Looked up:** the hashbrown `map.rs` (bfdf830b's parent) and #3587's `_in` methods; `reads_key`/`key_words` in `runtime/hash.nika`; and that `check --bounds FILE` gives the per-file prover figures without a `lower-std`.
3. **Checks:** `measure.nika` twice (one run died on the stale patch, wasted); about 10 table-side runs (all useful); `check --bounds`/`--asserts` (useful, and they caught a prover regression in my first draft); map/drain/entry tests, clippy, the `lower-std` fixpoint and `pre-push`. Wasted: the try where `insert` was only an `@inline` hint (no effect), and the try that probed by index but held the slot (identical code).
4. **Change that would have saved most:** a builder.md line saying a std performance variant can be tried by editing the lowered `.rs` in a sysroot copy, with `lower-std` only for the final version.
5. **What the issue lacked:**
   - broke I7: the naive cause (slot worked out of the index) was unmarked; holding the slot instead costs more through `lines()`.
   - rules-gap: no rule asks an issue to confirm that its measure command still runs on `develop`; `measure.nika` had broken since #3587.
   - knowledge: Measuring | `switch.patch` must be regenerated whenever `map.rs` changes, or `measure.nika` stops at `patch --reverse`.
6. **Traps the next builder will meet:**
   - Fact: Measuring | `benches/map/switch.patch` is a whole-file diff of `map.rs`; any `map.rs` edit needs it regenerated (hashbrown `map.rs` from bfdf830b's parent plus the `_in` methods), or `measure.nika` fails.
   - Fact: Measuring | LLVM's choice to inline map code flips naive's `str::lines()` into a per-line `bcmp` (+10 M); check `callgrind_annotate` for `memcmp` after any change to the entry's shape.
7. **For the next builder in this area:**
   - Fact: Measuring | key files: `crates/nikaia-std/src/runtime/table.nika`, `crates/nikaia-std/src/map.rs`, `benches/map/{measure.nika,switch.patch,README.md}`; run `nikaia run benches/map/measure.nika [-- NAME]`.
   - Fact: Measuring | 2026-12-15 at 0843f21c, against hashbrown: knuc −2.3 %, churn −1.1 %, std_map brc +4.0 %, 1brc +3.4 %, naive +2.4 %, k-nucleotide −0.1 %, binary-trees 0.0 %.
   - Fact: Ledger and bounds proofs | 2026-12-15 at 0843f21c, `check --bounds runtime/table.nika`: 24 of 25 indexes and 202 of 219 operations proved; `--asserts`: 244 of 244.
