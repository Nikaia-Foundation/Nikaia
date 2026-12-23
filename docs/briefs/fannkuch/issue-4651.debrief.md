1. **Cost:** waiting, not turns. I ran three build/`lower-std` cycles. The first was cut by my 590 s timeout, and the third (about 18 minutes) came mostly from rewording the `NK1420` message after the build. Pre-push's `expectations` step also ran past 10 minutes.
2. **Looked up:** how the checker can learn the CPU level (`CPU_LEVEL`/`CPU_ARCH` in `comptime_run.rs`), that `nikaia-std` denies `unsafe`, how an unsafe crate is laid out, and the linker for an aarch64 build.
3. **Checks:** four new tests at both settings and on the old binary, 39 test programs, 108 `it` tests, clippy, fmt, Miri, pre-push, callgrind, `--time`, and an aarch64 build under qemu. Wasted: the cut cycle, the first aarch64 build (no linker set), and my own 15-round timing, which was noise. I did not rerun `expectations` whole after re-recording its two red tests.
4. **One change:** `builder.md` should say to settle a new refusal's wording before the first cycle, and to run pre-push in the background when a `check_*.nika` changed.
5. **The issue lacked:**
   - `wrong I11`: it puts the `asm!` in `crates/nikaia-std/src/`, which denies `unsafe` (ADR-218).
   - `broke I11`: it does not name `check_host.nika`, `check/host.rs` and `comptime_run.rs`, which the width check needs.
   - `rules-gap`: ADR D2's `reg` for a float costs a `movq`, against the ADR's own "no instruction of its own"; no rule asks for a check of the ADR's lowering.
   - `knowledge: Core | A new std module changes the module list in NK1186's help, so std_compiler_module_refused.stderr and std_private_module_refused.stderr are re-recorded with it.`
6. **Traps:**
   - `Fact: Core | An asm! or any other unsafe for std goes in its own crate under crates/unsafe/ with a safe face in nikaia-std/src, which denies unsafe (ADR-218).`
   - `Fact: Core | A new CheckHost method makes the first cargo build fail until lower-std has written the trait, so run lower-std first.`
7. **For the next builder:**
   - `Fact: Benchmarks game | fannkuch-redux counts 69.7 instructions a permutation at x86-64-v3, n 10 (70.7 before hint::here), 2026-12-22, d8d96848; measure with nikaia run benches/game/game.nika -- fannkuch-redux, about 1 minute.`
   - `Fact: Benchmarks game | An aarch64 build needs CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc, and RUSTFLAGS="--emit=asm=FILE,link" keeps its assembly.`
