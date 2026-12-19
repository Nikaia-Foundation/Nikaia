1. **What cost the most.** Checking the block-`Vec` harness under `cargo kani`. The scratch project first needed a `src/`. Then Kani crashed (ICE), so I tried four plain Rust harnesses to narrow it to `List`'s drop path. Before that, it cost one wasted cycle each for the NK2702 `split` reuse and the lowered file `lower-std` had not yet written.
2. **What I looked up that the brief could have handed me.** Where derived preconditions live: `derived_rows` in `bounds_derived.nika`, carried as `Proven.derived` in `crates/nikaia/src/bounds.rs`. That the block `Vec` has `From<Vec<T>>` (`task-block/src/list.rs:1200`). That a scratch `--kani` project needs a `src/`.
3. **Checks run.**
   - Run: the issue's probe, the known test on the old and new binary, `--kani` with `--filter a_counted_loop` and `prove_a_value_scaled`, the touched `--both-settings` filters, the fixpoint, fmt, clippy, `emit::` unit tests and pre-push.
   - Wasted: the first `--only expectations` run, which skips with nothing staged.
   - Self-inflicted: the `--known` run, which moved the test before its own commit, so I moved it back by hand.
4. **One change.** builder.md should say: "check a new Kani harness *shape* under `cargo kani` on a tiny project before building it into the compiler". The decision assumed `List::from` verifies, and it does not.
5. **What the issue lacked.**
   - `rules-gap`: the decision's rule 2 (build through `From`) was not checked against Kani. Kani crashes on `List`'s drop, so the harnesses it asks for never verify. My one-line "done" rests on the issue's own test crate verifying (it gets no block-`Vec` harness); the `bump` case in my test pins emitted text, not a verifying harness.
   - `wrong I7`, partly: `kani_all_proved` was not the place to change. Which sites a function's callers prove is not marked per site, only as derived preconditions, so the fix over-approximates.
   - `knowledge: Lowering | the prover's derived preconditions reach the emitter only through EmitContractsProven, which had no field for them.`
6. **Traps for the next builder.**
   - `Fact: Core | nikaia test --known moves a now-passing known test at once, so commit the known test before running it.`
   - `Fact: Core | pre-push's expectations step reports "skipped" unless the files are staged.`
   - `Fact: Syntax gaps | a split sequence cannot take .next() twice (NK2702); use .split(sep).nth(k) for each part.`
7. **Kani work area.**
   - `Fact: Kani | a harness that drops task_block::List ICEs Kani 0.68 (intrinsics.rs:243, I32 assertion); with mem::forget it verifies (2026-12-18, at 0221012f).`
   - `Fact: Kani | prove_a_value_scaled_in_a_counted_loop fails under --kani (grow_for, affine: loop invariant not inductive), already on e6a5119af (2026-12-18).`
   - `Fact: Kani | probe Kani on nikaia-std from a scratch Rust crate with CARGO_TARGET_DIR set to an existing test place's kani-target; one harness takes about 20 s.`
