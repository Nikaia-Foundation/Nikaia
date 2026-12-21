1. **Most time:** two runs of the map harness through `tools/kani.nika`, about 10 minutes each with no memory cap. CBMC reached 12.4 GB and the kernel killed processes. Running a scratch copy of the Kani crate with `ulimit -v` and `--harness X --exact` was what isolated the causes.
2. **Looked up:** the run's unwind bound is a fixed `#[kani::unwind(9)]` in `emit_kani_harness`. A harness is written only when the contract survives what the callers prove. A test's Kani crate lives at `test-places/<tag>/0-<name>/project/target/nikaia/build/kani-crate`. A build's stdout never reaches `nikaia test` when the build passes, so `tools/kani.nika` can only read a figure from a file.
3. **Checks:**
   - Useful: plain vs. contract harness, unwind 9 vs. 18, limit 64 vs. 1024 on the scratch crate; the driver test plus bless; the lower-std cycle; clippy; pre-push; `$NIKAIA_OLD` on the two red expectations.
   - Wasted: the first test version, whose precondition the callers proved, so no harness was written; and both uncapped full Kani runs.
4. **One change:** builder.md should require running a new Kani harness first as `cargo kani --harness X --exact` on a copy of its `kani-crate`, under `ulimit -v` and `timeout -s KILL`, before any `tools/kani.nika` run.
5. **What the issue lacked:**
   - `broke I5`: its probe was a hand-written `#[kani::proof] #[kani::unwind(18)]` harness, not the `proof_for_contract`/`unwind(9)` harness the Kani mode writes. So "proved" was never shown for the test it asked for.
   - `wrong I7`: it implied the limit alone makes the map test provable; the unwind bound and the contract mode's memory use each block it.
   - `rules-gap`: no rule asks a test-adding issue to have run its harness in the form the toolchain generates.
6. **Traps:**
   - Fact: Kani mode | The generated harness's unwind is a fixed 9 (`emit_kani_harness`, emit_function.nika), and any map read needs 17 for its 16-byte group load (`simd::Fixed<u8,16>::from_bytes`).
   - Fact: Kani mode | A function whose precondition all its callers prove gets no harness unless it also has a proved result; call it with unknown values, or give it an `ensures`.
   - Fact: Core | `tools/kani.nika` and `cargo kani` set no memory cap, and a map harness in contract mode grew CBMC to 12.4 GB and caused kernel kills; probe under `ulimit -v 7000000`.
7. **For the next builder here:**
   - Fact: Kani mode | Scratch measure: copy `.../build/kani-crate`, then `cargo kani --manifest-path kc/Cargo.toml --target-dir kt -Z function-contracts -Z loop-contracts -Z stubbing --harness H --exact -Z unstable-options --cbmc-args --max-field-sensitivity-array-size N`.
   - Fact: Kani mode | Map insert+get, plain proof at unwind 18: 47.6–47.9 s at limit 1024, killed at 300 s at limit 64; the contract form OOMs at 7 GB (2026-12-20, a6165bbc5, Kani 0.68.0).
