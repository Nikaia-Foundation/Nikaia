1. **What cost the most time:** the lowering cycles. There were four full `lower-std` and build rounds of about 10 minutes each, because editing `bounds_*.nika` makes std re-prove. One whole round went only on raising `WALK_VERSION`, which pre-push's `walk-version` step flagged only after a 9-minute pre-push. Two NK1245 refusals of `match` arms in `bounds_walk.nika` cost two quick extra rounds.
2. **What I had to look up:** how a narrowing conversion flows from checker to emitter. That is `narrowing_casts` → `bounding_conversion` → `emit_core_cast`, and the proof is used only when `overflow_removed`. I also looked up that ADR-285 D12 says "NK1241", while the build in fact stops the program at run time. And I found that `a_number_that_does_not_fit` measured only i32, i64, u8, u32 and u64. The brief could have named these entry points.
3. **Checks:**
   * Ran: the probes on the old binary, the known tests under `--known`, filtered program tests, the `it` modules `simd::` and `value_bounds::`, clippy, the fixpoint, pre-push, and callgrind before and after.
   * Wasted: none was wasted outright. The 9-minute pre-push was needed only because the walk-version raise wasn't known up front.
4. **One change that would have saved the most:** a builder.md line saying "a change to `bounds_*.nika` raises `WALK_VERSION` in `bounds_proven.nika` (x or y) in the same edit". It would have saved one 10-minute cycle.
5. **What the issue lacked:**
   * `wrong I5`: the comment's x86-64 bar of 170.2 is below HEAD's own figure, 171.93 at 5db88c830 under build_nikaia-style settings, so no change to the vector path can meet it.
   * `knowledge: Lowering and lower-std | a splat's argument type is never checked against the lane (signature "(x: ?) -> ?"), so a mismatch shows only as NK1343 from rustc.`
6. **Traps the next builder will meet:**
   * Fact: Core | Changing any of `bounds_walk.nika`, `bounds_proven.nika` or `bounds_frame.nika` requires raising `WALK_VERSION` in `bounds_proven.nika` (x when proofs may be unsound, y when the change only proves more), or pre-push's `walk-version` step goes red.
   * Fact: Lowering and lower-std | A `match` whose arms produce `inner` (a view) and `args[0]` (a copy) is NK1245; pass each one to a helper function instead.
   * Fact: Probes | `nikaia check --bounds` doesn't list narrowing conversions; whether one was proved shows only in the generated `target/nikaia/gen/<pkg>/<pkg>.rs` of a build with overflow checks off (`as i8` against `try_from`).
7. **Facts for the next builder in this area (Measuring):**
   * Fact: Measuring | fannkuch-redux `speed.nika` is measured by copying it into a project with build_nikaia's `nikaia.toml`, building with `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=CPU`, and running `NIKAIA_RUNTIME_CONFIG=runtime.toml valgrind --tool=callgrind target/nikaia/bin/game 10`; divide Ir by 3,628,800.
   * Fact: Measuring | On 2026-12-20, at x86-64-v3: 69.61 instructions a permutation at 5db88c830, 67.61 at adeaedb31.
   * Fact: Measuring | On 2026-12-20, at x86-64: 171.93 instructions a permutation at both 5db88c830 and adeaedb31.
