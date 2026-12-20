1. **Most cost:** building a crate Kani could check. A scratch `.nika` passed `lower --kani` with no harness, because its callers prove the precondition. Then I found the kani-crate that `nikaia test --kani` writes, under `/root/.cache/nikaia/test-places/<hash>/0-p/project/target/nikaia/build/kani-crate`, and pasted the probe into it. That took about 8 turns.
2. **Looked up:** where `forget` is emitted (`emit_kani_harness` in `emit_function.nika`), the kani-crate path and the `cargo kani` flags (`project_drive_cargo_kani`), and the Kani version pinned in the workflows (0.68.0). I also had to establish that the Kani main build used for #4121 had been deleted.
3. **Checks run:** the `forget` harness (0.5 s, useful), the drop harness under `proof_for_contract` and under plain `kani::proof` (0.4 s each, both crashed; these settled it), and one `nikaia test --kani` to get the crate (24 s). Wasted: the first `lower --kani` of a probe that got no harness.
4. **Change to the brief:** a Kani issue's brief should name the Kani that is installed and the one the issue's probe needs. That would have shown in turn 1 that 0.68.0 cannot compile a block `Vec` drop.
5. **What the issue lacked:**
   - `broke I3`: it does not name "Kani mode: no harness reaches catch_unwind" (#4167) as a dependency. On the pinned Kani its Done-when cannot hold before that fix.
   - `broke I5`: its probe was measured on Kani main 9bf41c8, which is no longer on the machine, and it says nothing of how the probe behaves on the pinned 0.68.0.
   - `knowledge: Probes | a Kani probe on Rust runs fastest by copying the kani-crate that nikaia test --kani wrote (under ~/.cache/nikaia/test-places/<hash>/…/build/kani-crate) and editing its harness, with cargo kani --manifest-path on the copy.`
6. Traps the next builder will meet:
   - `Fact: Core | Kani 0.68.0 (the pinned KANI_VERSION) crashes at kani-compiler intrinsics.rs:243 on any harness that drops a nikaia_std block Vec, so a harness without forget cannot be checked locally until #4167 lands.`
   - `Fact: Probes | a test program whose callers prove a function's precondition gets no Kani harness for it, so a Kani probe needs a caller that leaves the precondition open, or a hand-written harness.`
7. Facts for the Kani work area:
   - `Fact: Kani | cargo kani --manifest-path <kani-crate>/Cargo.toml --target-dir T --output-format terse -Z function-contracts -Z loop-contracts -Z stubbing --harness H, with RUSTC_WORKSPACE_WRAPPER, RUSTC_WRAPPER and NIKAIA_RUSTC_WRAPPER unset, is the command nikaia test --kani runs.`
   - `Fact: Kani | 2026-12-20 at 3849e97f8, Kani 0.68.0: the #4209 probe with forget is SUCCESSFUL (0 of 362 failed) in 0.49 s; without forget it crashes at intrinsics.rs:243.`
