1. **Most time:** aarch64. No cross gcc, qemu, Miri or any way to count instructions was installed, and qemu's `in_asm,exec` block log undercounted. The unrolled form and my first NEON path both regressed on aarch64 (128 a permutation, then 70.0 against 68.6; the hash probe +22 %), and each showed up only after a measurement.
2. **Looked up:** the `simd` contracts in `std.contracts` (no `i8` scalar, so no run-time `i8` splat), the `byte_blocks` patterns, which perf-gate rows run on aarch64, and how `game.nika` builds (its `nikaia.toml`, cd into its work dir).
3. **Checks:** callgrind counts of probes against HEAD's `std` via `NIKAIA_SYSROOT` were the most useful. Also: the plain-Rust control, the hash-table probe on all three targets, the simd tests, Miri, clippy and pre-push. Wasted: the first `game.nika` run (relative `$NIKAIA`, exit 127), the second (my grep filtered out the table), the `in_asm` qemu count, and the loop-form `select`/compare try (no change).
4. **One change:** whenever an order asks "no target counts more", hand the builder the aarch64 measure command and the cross-toolchain setup.
5. **What the issue lacked:**
   - `wrong I11`: "Not changed: the compiler" could not hold; the goal needed a `std` fix (175.0 a permutation with `std` untouched).
   - `rules-gap`: the supervisor's aarch64 condition named no measure command and no baseline figure.
   - `knowledge: Measuring | the perf gate counts fannkuch-redux.nikaia on aarch64 at 1 % tolerance, so an aarch64 regression goes red after the push.`
6. **Traps:**
   - Fact: Measuring | An aarch64 binary's instructions are counted exactly with `qemu-aarch64 -one-insn-per-tb -L /usr/aarch64-linux-gnu -d exec,nochain -D /dev/stderr BIN ARGS 2>&1 >/dev/null | grep -c '^Trace'`; `-d in_asm,exec` without `-one-insn-per-tb` undercounts.
   - Fact: Core | `game.nika` needs an absolute `NIKAIA=` path, since it cds into its work directory (relative fails with exit 127).
   - Fact: Measuring | A `simd::Fixed` that a loop carries can be split by LLVM into parts; a 16-byte load of a `splat` (a memset) costs a multiply and an 8-byte broadcast where the bytes set one by one give one `pbroadcastb`.
7. **For the next builder here:**
   - Fact: Benchmarks Game | `nikaia run benches/game/game.nika -- fannkuch-redux` (absolute `NIKAIA`): `speed.nika` counts 69.6 instructions, 1.147 mispredicts, 1076 tokens a permutation at x86-64-v3 (2026-12-20, 9566ac047); plain-Rust control of the same form 67.5.
   - Fact: Benchmarks Game | fannkuch on aarch64 (qemu count, n 8→9): 68.61 a permutation before, 62.13 after (2026-12-20, 9566ac047); x86-64 `fannkuch_bytes` 181.549, unchanged.
   - Fact: Benchmarks Game | The remaining 2 instructions a permutation over the control are the unsigned `u8` compare; `Fixed[i8, 16]` cannot be splat at run time (NK1122), filed as a `Found:`.
