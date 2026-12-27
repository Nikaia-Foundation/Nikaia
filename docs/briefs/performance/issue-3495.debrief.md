1. **What cost the most:** the per-call cost of `println`. It took repeated callgrind rounds (TLS with a dtor, a state TLS that was not inlined, the Drop guard, inlining) to get from 48.3 M to 40.2 M Ir. Only after that did I see that "no lock per call" cannot be done in `nikaia-std`, which denies unsafe code.
2. **What I looked up that the brief could have handed me:**
   - `#![deny(unsafe_code)]` in `nikaia-std/src/lib.rs`, and that unsafe code goes in `crates/unsafe/*` under ADR-218.
   - std is built at opt-level 3 whatever the program's level (`orchestrator/src/project.rs`), so O1 and O3 differ only in program code.
   - `process::Stream::Inherited`, and the re-run-self-as-child test pattern from `stdout_and_stderr_into_one_file_keep_their_order.nika`.
   - `nikaia run` refuses a file under `tests/compiler/tests`.
   - Nikaia's `0..N` includes N.
3. **Checks:** `cargo check -p nikaia-std`, callgrind at O1 and O3, the new test plus the `stdout_`/`panic`/`process_`/`async_stdout` filters, the lower-std cycle, clippy, pre-push, and the commit dry-run.
   - Wasted: the lower-std cycle (about 7 minutes) for a comment-only change to `stdout.nika`.
   - Wasted: the `io::` unit tests, which filtered to 0 tests.
   - Wasted: several callgrind rounds on micro-tuning that could never close a gap the lock itself causes.
4. **Change that would have saved the most:** the issue or brief should say up front that "no lock per call" needs unsafe code, so either name the `crates/unsafe/*` crate and its ADR, or say the safe path is the goal. That decides in the first turns whether the run is partial.
5. **What the issue lacked:**
   - broke I5: the Done-when figure (fewer Ir than Rust) is not judged against what safe std can reach. A Mutex per call costs about 46 Ir more per call than Rust.
   - broke I6: an open decision (an unsafe crate for a thread-owned slot) was filed as `ready`, not as `decision`. My report wrongly said `Issue: complete`.
   - knowledge: Core | nikaia-std denies unsafe code, so a lock-free runtime structure needs a `crates/unsafe/*` crate under ADR-218.
   - knowledge: Lowering | an f-string hole of an `impl Error` type calls `message()` inside `format_args!`, so a print in it is truly nested.
6. **Traps:**
   - Fact: Core | nikaia-std is always built at opt-level 3, and programs build against the working tree's std, so an io.rs edit shows up in a probe without rebuilding nikaia.
   - Fact: Core | `nikaia run` refuses a file under `tests/compiler/tests`; try a test program on a scratchpad copy, then use `nikaia test --filter NAME --bless`.
   - Fact: Core | a stdout test re-runs itself as a child through `sh -c` with `$(tr '\0' ' ' < /proc/$PPID/cmdline)`; for a child that writes into its stdout, pass `stdout: process::Stream::Inherited`.
7. **For the next builder in this area:**
   - Fact: Output buffering | the files are `crates/nikaia-std/src/io.rs` (Slot, registry, `out_call`), `abort.rs`, `process.rs`, `rt/mod.rs`, `rt/pool.rs` and `runtime/stdout.nika`.
   - Fact: Output buffering | measure with a 100000× `println(f"line {i}")` probe at opt-level 1 and 3, blocking runtime config, `valgrind --tool=callgrind` into /dev/null.
   - Fact: Output buffering | 2026-12-10, commit 0ac3e6aa: O1 40,568,014 and O3 40,154,523 Ir; the Rust BufWriter reference 39,117,843 and 36,117,644; before (3ddb194c7) 48,712,844 and 48,318,322.
