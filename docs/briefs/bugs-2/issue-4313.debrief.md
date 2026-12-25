1. **Cost:** five builds that recompiled the compiler or `std` (one 85 s, two about 165 s, the rest near-instant), and rebuilding evidence the cut-off run had not written down. The draft said `Tests: PENDING` and did not mention its probes of a temporary `std` function, so I built that function again.
2. **Looked up:** how a compiler file's `test` blocks run (`nikaia test --std --filter`), and the earlier run's probes, which I found only by searching another session's scratchpad.
3. **Checks:** fmt, clippy, `it` modules, 12 touched programs in both settings plus the new guard test, `--std` tests, `lower-std` fixpoint, pre-push. Wasted: nine program tests run with a `--skip` that the command refused, two `cargo test --lib` runs that matched 0 tests, and a first pre-push, red on six NK1261 warnings, whose `expectations` step had to run again.
4. **One change:** a resumed brief should name the cut-off run's scratchpad and list which probes ran, with their output.
5. **Issue lacked:**
   - `broke I5`: the probe needs `process::command`, which `develop` does not have, and the issue does not say so.
   - `wrong I7`: the suspected cause was only roughly right. `emit_sums.nika` had `From` for one hard-coded `std` sum, and `emit_core_flow.nika` had a separate `catch` defect.
   - `knowledge: Lowering and lower-std | A defect in calling a std function that develop lacks is probed by adding a temporary function to a runtime/*.nika, its std.contracts entry and its re-export, then restoring those files from the index.`
6. **Traps:**
   - Fact: Core | `test` blocks in `crates/nikaia-compiler/src/*.nika` run with `nikaia test --std --filter NAME`; `cargo test -p nikaia-compiler --lib` and `-p nikaia-std --lib` report 0 tests and still say ok.
   - Fact: Core | `nikaia test` in `tests/compiler` can rewrite the toolchain line of `nikaia.lock`; put HEAD's copy back before committing.
   - Fact: Core | A new parameter written `ref String` draws NK1261 and turns pre-push's `warnings` red; write `String`.
7. **Same work area:**
   - Fact: Error sums of std | A std function in Nikaia that fails with two types needs a `throws_sum` line in `std.contracts` and a line in `sum_probes` (`crates/nikaia-std/src/error.rs`); the test `std_sums_are_named_in_the_ledger` checks both.
   - Fact: Error sums of std | Key files are `emit_sums.nika` (`std_sums_of`, `std_sum_opened`) and `emit_core_flow.nika` (`emit_std_sum_caught`); no committed program runs `?` or `catch` on such a call yet (2026-12-22, 7fffe2c0).
