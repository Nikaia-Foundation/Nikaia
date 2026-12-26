1. **Most time:** getting an arm64 count without arm64 hardware. Cross-building `ring` needed clang plus fake `bits/wordsize.h` and `gnu/stubs-*.h` headers. Two scripts hung for about 20 minutes because `awk` read stdin when `ls` found no asm file. The local rustc 1.97 gave counts that did not match CI until I installed 1.100.1. Cargo 1.100 also writes `--emit asm` to `build/<crate>/<hash>/out/`, not `deps/`.
2. **Looked up:** how perfgate builds a row (`scripts/perfgate.nika`: opt-level 3, one codegen unit, no `--cpu`). How game.nika builds (`--cpu`, overflow checks off). That the CI arm64 counter is `perf`, not callgrind. Which rustc CI runs. The brief could have named all four.
3. **Checks:** the static count of the step loop's instructions, checked against callgrind on x86 (exact match) and against CI's arm64 baseline (within 1 a step). Callgrind at two step counts. An output md5 at 50,000,000 steps. `pre-push`. Wasted: every count at 1.97 on aarch64 (wrong compiler), the second set of builds with overflow checks on (no effect on the loop), and the `rec` form (inner loops, so the static count did not apply).
4. **One change:** a facts line saying how to count arm64 instructions here: the CI rustc version, the aarch64 target plus the clang settings for `ring`, and the step-loop counting method.
5. **The issue:**
   - `broke I7`: "the generic `array::from_fn` shuffle costs more" was not marked as suspected or traced. It was wrong: the reduction form barely mattered on aarch64. The cost was the scratch fields stored and loaded each step.
   - `rules-gap`: "measure on both platforms" without saying how, when builders have no arm64 host.
   - `knowledge: Measuring | CI's perf-aarch64 count for n-body.nikaia is 325 instructions a step, which the local rustc 1.97 does not reproduce (368).`
6. Traps:
   - `Fact: Measuring | The local stable rustc (1.97) is older than CI's (1.100.1 on 2026-12-15), and aarch64 codegen differs by about 40 instructions a step; reproduce CI with a separate toolchain via cargo +1.100.1 in a scratch project, never by updating stable.`
   - `Fact: Measuring | Cargo 1.100 puts --emit asm output in target/<triple>/release/build/<crate>/<hash>/out/<crate>.s, not in deps/.`
   - `Fact: Core | A script that awks a file from a failed ls glob waits on stdin for ever; add </dev/null.`
7. Work area (Measuring):
   - `Fact: Measuring | aarch64 asm without a host: rustup target add aarch64-unknown-linux-gnu; CC_aarch64_unknown_linux_gnu=clang, CFLAGS "--target=aarch64-linux-gnu -I<dir holding a bits/wordsize.h with __WORDSIZE 64 and empty gnu/stubs-32.h> -I/usr/include/x86_64-linux-gnu", RUSTFLAGS="-C linker=true", cargo rustc --release -- --emit asm; count the backward-branch loop holding fsqrt.`
   - `Fact: Measuring | n-body speed.nika step loop, rustc 1.100.1, 2026-12-15 at c7ff50b1: aarch64 313, x86-64 434, x86-64-v3 163 instructions (code before #3881: 324 / 433 / 201).`
   - `Fact: Measuring | The static loop count equals callgrind's per-step figure on x86 (510/514, 199/165 at rustc 1.97, 2026-12-15), so it stands in for a run when the loop has no inner branches.`
