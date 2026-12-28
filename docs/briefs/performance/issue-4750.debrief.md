1. **Cost:** the rebuild after the `cexport.nika` fix, about 25 minutes of `lower-std` and `cargo build`. Next came tracing why the native library counts were too high (a copied chunk, no task block).
2. **Looked up:** the C interface and exports of a `wasm32-unknown` library, ADR-284 D5/D6/D19, ADR-327 D14/D17/D18, how a lent `Bytes` lowers, and how `benches/vcf` builds and counts.
3. **Checks:** the new test on the old and new compiler, 20 library tests, clippy, pre-push, and the bench end to end twice. Wasted: a `pgrep` wait loop that hit its 10-minute limit, a clippy run whose result `head` cut off, and about five builds trying to reduce the std-warning probe.
4. **Brief change:** say that `wasm32-unknown` builds libraries only, so both sides must be libraries fed in chunks, and name `guide/web-library.md`.
5. **Issue lacked:**
   - `wrong I7`: it assumes a wasm32 benchmark can use the loop-turn region, but a library's entry point enters no task block.
   - `rules-gap`: it did not say that the stdin programs of `benches/vcf` cannot be built for wasm32 and need a library form.
   - `knowledge: Measuring | wasmtime runs under callgrind when its modules are compiled ahead with "wasmtime compile" and run with --allow-precompiled.`
6. **Traps:**
   - Fact: Measuring | Callgrind counts a large `memcpy` (`rep movsb`) as about one instruction a byte, so subtract a do-nothing library run on the same input.
   - Fact: Probes | `target/nikaia/gen/<package>/<package>.rs` holds the Rust of the last target built, so rebuild for the target you want to read.
   - Fact: Core | `u8` widens to `i64` without a cast (`n * 10 + (b - '0')`); `i64(b)` is NK1117 and `.to_i64()` NK1210.
7. **WebAssembly benchmarks:**
   - Fact: WebAssembly benchmarks | Key files are `benches/wasm/wasm.nika`, `driver.c`, `driver.wat` and `rust/idle`; measure with `nikaia run benches/wasm/wasm.nika [-- --records N] [--depth N]`, on x86-64 Linux only.
   - Fact: WebAssembly benchmarks | VCF, 100,000 records, native / wasm32: Nikaia 56,512,948 / 154,042,332, Rust 46,584,004 / 208,630,911 (2026-12-23, compiler of deae8e32).
   - Fact: WebAssembly benchmarks | binary-trees 16, native / wasm32: Nikaia 4,377,102,581 / 4,303,589,206, Rust 643,100,569 / 1,233,518,324 (2026-12-23, compiler of deae8e32).
   - Fact: WebAssembly benchmarks | With a block entered by hand around `report`, the Nikaia trees count 897,630,781 / 1,728,696,784 (2026-12-23, one-off build on 9053536e, before the fix).
