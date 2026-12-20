1. **Most turns:** finding where in `emit_core_calls.nika` a kept `map` of a `map` is written, and how the #595 fusion (`walk.fused`, `stepping_receiver`, `emit_list_steps`) decides what to fuse. After that, choosing between a hand-written loop and the list's own `map` with `__nikaia_apply`. The second was settled by E0282 and by `ListExt::map` keeping the list's kind.
2. **Looked up that the brief could have handed me:** ADR-chain-loop-v2 D1, D2, D5 and D6. The checker facts `fused_maps` and `float_maps`. `ListExt::map` and its `Mapped<U>` in `crates/nikaia-std/src/list.rs`. The #595 test `a_list_map_walked_by_its_iter_runs_element_by_element` to model mine on.
3. **Checks run:**
   - The old-binary probe, the background cycle and the fixpoint rebuild.
   - The new test in both settings, plus a run on `$NIKAIA_OLD`.
   - `--filter` runs: `element_by_element`, `an_overflow_in_a_chain`, `map_`, `chain`; then cargo fmt, nikaia fmt and clippy.
   - **Wasted:** the `chain` filter run. Two programs failed only under parallel load and passed alone. So did the `nikaia run` on a test file, which refused it as not the entry point.
4. **Biggest saving:** tell builder.md that `nikaia test --bless` writes no `.stderr` for a program that exits 0 but prints a crashed-task line. The test needs that `.stderr` written by hand, and should be checked to fail on the old binary.
5. **What the issue lacked:**
   - `knowledge: Lowering | a kept map chain must keep its list's kind, and ListExt::map already does; a closure-typed step needs the generic __nikaia_apply to avoid E0282.`
   - `knowledge: Core | a fused chain reports an overflow at the line of its first lambda, not at the operation's own line (#595 does the same, line 27).`
   - `rules-gap`: the issue had no example program with its expected output. The overflow-order property (D2) was what proved the fusion.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test --bless does not create a missing .stderr; write it by hand when the program prints a crashed-task line.`
   - `Fact: Core | nikaia run refuses a tests/compiler/tests/*.nika file; run it through nikaia test --filter NAME.`
   - `Fact: Lowering | a change to an emit_*.nika adds lines to compiler/nikaia.proofs in lower-std; commit it with the lowered files.`
7. `Fact: none`
