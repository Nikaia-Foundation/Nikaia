1. **Most turns:** working out the cross-file design space, about 20 turns. I read `bounds_proven`, `bp_pre_walks`, `BoundsBeside`, `bounds.rs` and `question_of`, the proof loop in `panics.rs`, the cache key in `sysroot_cache`, and `benches/work.baseline`. Only then could I see that every mechanism runs into either the work gate or the uncached-versus-cached determinism problem.
2. **Lookups the brief could have handed me:** the call chain from the host (`proven_asked`, the single entry into `bounds_proven`) to `bounds_returns`. Also the fact that `sysroot_declared` cuts the bodies of other files out of a file's cache key, and that the work gate counts walks per file.
3. **Checks run:** the probe on `$NIKAIA_OLD` in its one-file and two-file forms, and `--bounds-trace` on both. All were useful. The probe on the stale `target/fast/nikaia` was wasted; the binary-age check came first and showed it was stale.
4. **Change that would have saved most:** a builder.md rule that a prover change which walks more bodies is measured against `benches/work.baseline` before anything is built, with the command to do it.
5. **What the issue lacked:**
   - rules-gap: the decision comment settles *whether* found facts cross files, not *how*. It does not say which book keeps the cross-file questions, how the map reaches the emit and check callers, or what happens to the work-gate figures.
   - broke I7: the suspected cause has no file-level trace past `bounds_returns`; the real fix point is `bp_pre_walks` plus the host's `beside` parameter.
   - knowledge: Prover | `bounds_proven` gets only a `BoundsBeside` summary of each other file, never its bodies or found returns.
6. **Traps the next builder will meet:**
   - Fact: Prover | A found fact that crosses files must reach `proven_for_lowering` (`panics.rs`), `proven_taken` (emit) and `question_of` alike, or a build with a cached ledger lowers differently from a fresh one.
   - Fact: Prover | Walking another file's body from the caller's proof adds walks and questions per file that `benches/work.baseline` counts, and raising those figures is the owner's decision.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | Key files: `bounds_proven.nika` (`bp_pre_walks`), `bounds_walk.nika` (`bounds_returns`), `crates/nikaia/src/bounds.rs` (`proven_asked`, `question_of`), `contracts/panics.rs` (the parallel proof per unit), and `sysroot_cache.nika` (`sysroot_declared`, `sysroot_names`).
   - Fact: Ledger and bounds proofs | Measure with `check --bounds pk/src/main.nika` and `--bounds-trace main.nika:3`. On 2026-12-14 at 4f479b77d, the two-file probe gave 0 of 1 indexes proved and the one-file probe 1 of 1.
