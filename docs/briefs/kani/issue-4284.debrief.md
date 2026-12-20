1. **What cost the most:** the CBMC runs that timed out. Every shape ran into the 200 s limit, both with no unwind bound and with the 128 and 256 limits. The field-sensitivity sweep (128, 256, 512, 1024, each case one harness) was the slow part. A close second was the first version of the test, which proved before the fix, so I wrote it again with a `set` and ran the 420 s check on the old binary.
2. **What I looked up that the brief could have handed me:** ADR-proof-kani-v1 D4 amendment 4 (commit 0e7811106), which had already decided on a raised limit that no code implemented. Also `project_drive_cargo_kani` as the only caller of cargo kani, task-block's `hand_back` and `Block::drop` loops (lib.rs:332 and :1466), and the harness condition in `emit_function.nika` (only free, non-generic functions with at least one proved site get a harness).
3. **Checks run:**
   - Useful: the `--verbose` runs, the limit sweep, the sizes printed with `size_of`, `tools/kani.nika` on the old and new binary, `kani_mode_off_writes_the_same_rust`, and the new test through `nikaia test --filter`.
   - Wasted: the `--default-unwind 9` runs without the flag (they only confirmed that the Box shapes already pass) and the first test version.
   - Not run: I did not check pre-push's 2 failing tests (`let_moved_read_again`, `a_moving_field_…`) against `develop`. I judged them unrelated from my diff alone.
4. **One change that would have saved the most:** a builder.md line saying that a Kani timeout should be checked first against CBMC's object-size limit (`--max-field-sensitivity-array-size`), and that `--cbmc-args` needs `-Z unstable-options` and must come last.
5. **What the issue lacked:**
   - broke I4: there is no Needs/Part of line.
   - wrong I7: the issue says CBMC loses Block/Housed constants on a copy. In fact any heap object over 64 bytes is not tracked field by field, and a Crossing is at least 512 bytes.
   - rules-gap: the issue does not link amendment 4 of #4328, which had already decided the fix.
   - knowledge: Core | The generated harnesses already carry `#[kani::unwind(9)]`, so hand-written probes without it do not reproduce what `nikaia test --kani` checks.
6. **Traps the next builder will meet:**
   - Fact: Lowering | CBMC tracks a heap object field by field only up to `--max-field-sensitivity-array-size` elements (default 64; Kani counts bytes), so loops over larger objects never close; the Kani run now passes 1024.
   - Fact: Core | `cargo kani --cbmc-args` needs `-Z unstable-options` and takes every argument after it, so it goes last.
   - Fact: Core | A private fn returning `SharedMut` lowers as `Rc<Local>`; only a `pub fn` result stays `Arc<lock::Crossing>` (ADR-037 D7), so a Crossing test needs a public fn.
7. **For the next builder in this work area:**
   - Fact: Kani proofs | Key files: `project_drive.nika` (`project_drive_cargo_kani`, `project_drive_kani_field_limit`), `emit_function.nika` (`emit_kani_harness`, line ~3487), task-block `lib.rs`; measure with `nikaia run tools/kani.nika -- TEST`.
   - Fact: Kani proofs | Size of `lock::Crossing<(i64,i64)>` 512 bytes, `<String>` 520, Block 376; the Box+drop/access and Arc+access probes take 5/6/10 s at limit 1024 and time out at the default (Kani 0.68.0, 2026-12-20, commit 3e2be501).
   - Fact: Kani proofs | Map probe at limit 128/512/1024: 27/32/35 s, 0/7301 failed; `tools/kani.nika` on the crossing, dropped-block-vec and contract-harness tests proved 5 harnesses in 53 s (2026-12-20, 3e2be501).
