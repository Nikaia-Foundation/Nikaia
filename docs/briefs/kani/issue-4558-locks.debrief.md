1. **Most cost:** the Kani runs. #4512 ran out of memory twice, after about 1300 s and then 1508 s. #4521 took 548 s and 536 s, then 747 s with the cut. The first `nikaia test --kani` run hid CBMC's output, so I had to rerun cargo kani directly on the generated crate to see where it died. Before that, a first build failed on E0308 (`tasks.rs`'s `locked(&std::sync::Mutex)` used on `group.rs`'s `Slot`), which forced routing all of nikaia-std.
2. **Looked up:** nikaia-std is `#![deny(unsafe_code)]`, so a lock needs its own `crates/unsafe/` crate under ADR-218 (README, four checks, a D4 row). Also: `--cbmc-args` needs `-Z unstable-options`, and amendment 9 (#4553) was not in the tree, so the scratch copy needed its io.rs.
3. **Checks:** check-unsafe-crates (Miri) on single-lock, cargo build, clippy on the workspace, pre-push, and four Kani runs. Wasted: `cargo test -p nikaia-std --lib` (0 tests) and the `nikaia test --kani` run, which only said "status 6".
4. **Change that would have saved the most:** have the brief say "a Rust type with `unsafe` goes in a new `crates/unsafe/<crate>` (ADR-218)" and "run the probes with cargo kani on the generated `kani-crate`; `nikaia test --kani` hides CBMC's output".
5. **What the issue lacked:**
   - `broke I3`: it depends on amendment 9 (#4553, open) but does not name it as `Needs #4553`. Neither probe can verify in the tree until #4553 is built.
   - `knowledge: Kani | the Thrown Backtrace and the gate.rs sort are the next CBMC costs once the locks are cut`.
6. **Traps:**
   - Fact: Core | `nikaia test --kani` prints only "CBMC failed with status 6"; run `cargo kani --manifest-path <build>/kani-crate/Cargo.toml --target-dir <build>/kani-target -Z unstable-options --cbmc-args ...` to see the trace.
   - Fact: Core | nikaia-std denies `unsafe`; a Kani arm that needs a `Sync` cell goes in a `crates/unsafe/` crate, which can be no_std-free and checked by Miri.
7. **Next builder in this area:**
   - Fact: Kani | the runtime locks are `crates/nikaia-std/src/rt/sync.rs` → `crates/unsafe/single-lock`; the probes' scripts are `k4512.sh`/`k4521b.sh` (cargo kani, `ulimit -v 7812500`, field-sensitivity 1024).
   - Fact: Kani | 2026-12-21, cf6eea48 plus amendment 9 on scratch: #4512 out of memory at 1508 s in the u64 `sort_unstable` (gate.rs `pump_due`, suspected); #4521 out of memory at 536 s (memchr, `Buf::spill`), and at 747 s with the failure report cut, now in `Backtrace` drop glue (error.rs `Thrown.trace`, suspected).
