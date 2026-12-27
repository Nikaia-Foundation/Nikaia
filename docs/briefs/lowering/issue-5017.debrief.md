1. **Most time:** measuring, not building. I did about 20 whole `lower-std` runs in four rounds, over an hour of wall time. The edit itself took one turn.
2. **Looked up:** what `lower-std` caches beyond the salt (`walks_root`, `own_key` in `crates/nikaia/src/bounds.rs`; `walker_kept.nika`), and whether a serial switch reaches `panics::infer` (none does).
3. **Checks:** build, fmt, clippy, `lower-std` fixpoint, 4 `it` tests, 12 `panic` programs and pre-push (1086 expectations), all green. Wasted as timings: the first two A/B rounds (one partly warm, one with the new binary on HEAD's tree), though their output comparisons held. The third and fourth rounds still left the lap's gain within noise.
4. **One change:** have `builder.md` say that a gain under about 10 % of a lap is timed on the changed part itself, by a temporary trace running old and new in one process. That one run gave the clear figure (3.78/4.15 s to 1.07/1.15 s).
5. **Issue lacked:**
   - `rules-gap`: *Done when* asks for a drop of the whole lap without its run-to-run spread or a number of runs; the gain is about 3 s, and fair cold laps of one binary differed by up to 9 s.
   - `knowledge: Measuring | A fresh NIKAIA_LOWER_CACHE_SALT alone is not a cold lower-std, since ~/.cache/nikaia/walks is not keyed by it.`
6. **Traps:**
   - Fact: Measuring | A cold `lower-std` needs an empty `XDG_CACHE_HOME` per run beside the fresh salt; with the salt alone a second run of the same binary took the compiler's `panics` lap from 45.9 s to 22.1 s (2026-12-24, 7c110b589).
   - Fact: Measuring | In an A/B of `lower-std`, give each binary a `--sysroot` copy of the sources it was built from; otherwise it prints `every file's bounds are walked`, keeps half the walk files (2961, not 5922) and its lap is not comparable (2026-12-24, 7c110b589).
7. **Next builder:**
   - Fact: Ledger and bounds proofs | The package's `panics` pass is `infer` in `crates/nikaia/src/contracts/panics.rs`, its plan `package_plan.nika`; measure with `NIKAIA_LOWER_TIMES=1`, line `ledger panics`, the compiler package being the third such total.
   - Fact: Ledger and bounds proofs | Cold `panics` lap of the compiler package (293 files, 4 cores): mean 52.2 s at 7c110b589 (48.0 to 57.1), 49.5 s at 6c19dcb1 (47.3 to 52.4), 4 runs each, 2026-12-24.
   - Fact: Ledger and bounds proofs | In that pass `bounds_offered` over all files takes 1.1 s on 4 cores (about 4 s serial) and `bounds_free_functions` 2 ms (trace run, 2026-12-24, 6c19dcb1's code).
