1. **What cost the most.** A second defect: the lowering dropped `.cloned()` on a walk over a list of tuples. The first guess was the tuple's view parts, which was wrong. It took two build cycles and a temporary `eprintln!` in the lowered Rust to see that the checker types the item of `Vec[(A, B)].iter()` as a plain tuple with no view. Only `lent_walks` knows it is lent. The fix also needed a bootstrap: one lowered line patched by hand so the fixed binary could build.
2. **What I looked up.**
   - How ADR-282 D4 `owned_texts` flows from the checker to `emit_core_string`.
   - Where a list literal's items are marked owned (`check_core_args`).
   - The `Seq::cloned` contract, and how `check_core_method_cloned` sets `owned_clones`.
   - That `nikaia lower` caches its output by file, so re-lowering an unchanged file does not show a debug print.
3. **Checks.**
   - Run: the cycle (lower-std, build, fixpoint), both new tests with `--both-settings` and on `$NIKAIA_OLD` (both failed there), 87 related tests, `cargo fmt`, pre-push.
   - Wasted: one cycle on the tuple-parts guess. Also `nikaia lower` on a file in `tests/compiler/tests` wrote `.rs`, `nikaia.contracts` and `nikaia.derived` into the tests folder, which I removed by hand.
4. **Change that would save the most.** Builder.md should say how to do a bootstrap. When a fix in the checker is needed before compiler code that uses it can build, a lowered line may be patched by hand once and confirmed by the fixpoint. It should also say that a defect fix cannot be split into its own commit without re-lowering, because `LOWERED_DIGEST` covers every lowered file.
5. **What the issue lacked.**
   - `wrong I7`: the issue says a list of plain texts works. `let mut l = ["x"]; l.push(f"s{n}")` fails in rustc the same way.
   - `knowledge: Lowering | a walk over a list of tuples has a plain tuple as its item type; whether it is lent is only in state.flow.lent_walks.`
6. Traps for the next builder:
   - `Fact: Core | nikaia lower FILE writes FILE.rs, nikaia.contracts and nikaia.derived beside FILE, so lower a copy in the scratchpad, never a file in tests/.`
   - `Fact: Lowering | nikaia lower reuses its output for an unchanged file; change the file to see a checker debug print again.`
   - `Fact: Lowering | LOWERED_DIGEST in lowered.rs covers every lowered file, so a defect fix and the code that needs it go in one commit, or the defect fix is lowered and built on its own first.`
7. `Fact: none`
