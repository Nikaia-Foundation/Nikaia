1. **Most time:** very little was lost. The probe script's first run could not find the binary (it is at `target/nikaia/bin/<name>`). The test draft used `i8`, which Nikaia does not have, and took one more run.
2. **Looked up:** where `nikaia build` puts a project's binary, that Nikaia has no `i8`, and the pattern of the earlier fix (bcfa6cd2b: `one_register`, `compare16`/`select16`). Naming that commit in the brief would have saved the reading.
3. **Checks run:** the probe pair under callgrind before and after, an objdump of the loop, clippy of `byte-blocks` (x86-64 and aarch64), `check-unsafe-crates.sh`, Miri on aarch64, clippy of `nikaia-std`, the new test in both settings, and pre-push. The aarch64 Miri run was wasted: the crate's tests don't call `lanes16`, so it showed nothing.
4. **One change:** for a cost defect in std, the brief should say that no known-defect test can show it, and that the callgrind count is the evidence. I5a's known-test step doesn't fit a defect that changes no output.
5. **What the issue lacked:**
   - `wrong I5`: the Found's figure (11.5 a turn) and output (1) were not what HEAD gives (6.5 a turn, output 9).
   - `rules-gap`: no rule says what test pins a cost-only defect.
   - `knowledge: Measuring | a project's binary from nikaia build is target/nikaia/bin/<package name>.`
6. Traps the next builder will meet:
   - Fact: Probes | Nikaia has no `i8` (NK1135), so a `simd::Fixed[i8, 16]` path in std cannot be tested from a Nikaia program.
   - Fact: Measuring | a std-only Rust change needs no compiler rebuild for a probe, since `nikaia build` compiles the working tree's `nikaia-std`.
7. What the next builder in this area needs first (the `simd` byte lanes):
   - Fact: Measuring | the per-turn cost of a simd loop is callgrind at n 1e6 and 2e6, difference / 1e6, on `nikaia build --cpu=x86-64-v3` with `[build.x86_64-linux] opt-level = 3, codegen-units = 1` and `RUSTFLAGS='-C overflow-checks=off'`.
   - Fact: Measuring | the #4418 probe loop (`v = ramp.lookup(v.wrapping_sub(ramp) & low)`) counts 6.5 instructions a turn at b07d679d5 and 3.25 at 2bbb6266 (2026-12-20); the compare-and-select loop counts 2.25.
   - Fact: Measuring | 16-byte-lane ops route through `crates/unsafe/byte-blocks` (`compare16`, `select16`, `lanes16`), reached from `one_register` and `by_register` in `crates/nikaia-std/src/simd.rs`; `wrapping_mul` and the shifts still go lane by lane.
