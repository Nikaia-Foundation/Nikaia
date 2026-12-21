1. **Most time:** finding every way the code reaches `catch_unwind`. The issue named only the JoinHandle drop. Each other source (`rayon::spawn` in `on_pool`, and the destructors of the thread-locals `SITE`, `MINE`, `RESERVED` and `CURRENT`) only showed up after another round of bisect harnesses. Long CBMC runs also cost time: in_task ran 30 min with no verdict, and `f_onpool` hit its limit too.
2. **Looked up:** the D4 amendment pattern for thread-locals in task-block, how `tools/kani.nika` picks and judges programs, and the fact that the Kani mode writes no harness for an async fn. The brief could have handed me all three.
3. **Checks run:**
   - Useful: `--only-codegen` bisects, h7 full verification, cargo check, fmt, clippy, pre-push.
   - Wasted: the 30-min in_task CBMC run, and the println harness. The println harness became a pin candidate only after the fix, and it crashed CBMC (status 139).
4. **One change:** builder facts should say that under `cfg(kani)` any reachable `thread_local!` with drop glue, or any `rayon::spawn`, makes kani-compiler panic, and that `--only-codegen` bisects it in seconds.
5. **What the issue lacked:**
   - `wrong I7`: it named only the JoinHandle drop as the cause, but rayon's spawn and the thread-local destructors on the same path panic too.
   - `broke I5`: its test item cannot be met until #4414 adds async harnesses, and the issue does not say so.
   - `knowledge: Kani | the Kani mode writes harnesses only for sync functions whose every index and operation is proved, so no generated harness reaches the runtime today`.
6. **Traps for the next builder:**
   - `Fact: Kani | kani-compiler 0.68 panics at intrinsics.rs:243 on any reachable catch_unwind, including a thread_local! destructor's registration and rayon::spawn; wrap the value in crate::rt::Kept (ManuallyDrop under cfg(kani)).`
   - `Fact: Kani | Instant::now reaches clock_gettime, which Kani does not support, so a harness through a task gate fails until a cfg(kani) clock is decided.`
   - `Fact: Kani | a cargo kani build reused from cache prints "Finished in 0.2s" and proves nothing; only a fresh VERIFICATION line counts.`
7. **For the next builder in this area:**
   - `Fact: Kani | 2026-12-21, commit 028f67749: h7 (admitted(Adaptive::new())) verifies in 4.3 s; a Waiting::during harness fails in 7.4 s on clock_gettime; __nikaia_kani_in_task gets no verdict within 30 min (ulimit -v 7812500, --max-field-sensitivity-array-size 1024).`
   - `Fact: Kani | key files for the runtime under cfg(kani): crates/nikaia-std/src/rt/{worker,mod}.rs, tasks.rs (spawn_on_pool), task/gate.rs, io.rs (MINE).`
