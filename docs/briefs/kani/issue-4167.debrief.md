1. **What cost the most:** bisecting why CBMC ran out of memory on the harness. Each probe of the generated Kani crate took 3–10 minutes, and the terse output hid which loop CBMC was unwinding. Only one `--verbose` run (150 s) showed the futex `lock_contended` spin. Before that I lost probes to guesses about `weighed` and the allocator.
2. **What I looked up:**
   - which Nikaia shapes reach `rt::caught` (only a crossing lock, a task or a `par` body);
   - how the emitter picks `lock::Local`, the atomic form or `Arc<Crossing>`;
   - the harness emission rules in `emit_function.nika` (sync, non-main, every check proved, `unwind(9)` under a contract);
   - the `cargo kani` flags in `project_drive.nika`;
   - task-block's `Housed`/`Block` and its allocator.
3. **Checks:** useful were the plain-Rust probe crate (it showed `thread::current()` causes the crash), the stack-versus-`Box` split, the build, clippy and `kani_mode_off`. Wasted were the 600 s timeouts on the `Arc`/weighed forms, the allocator `cfg(kani)` change and its rerun, and the `--default-unwind 3` run.
4. **One change that would save the most:** builder.md (or the Kani facts) should say: bisect a Kani timeout with `--verbose` and count the `Unwinding loop` lines first, with `timeout 200`, never by trying probe after probe.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not say that the only harnessable path to `rt::caught` is a crossing `SharedMut`, which the emitter always puts in an `Arc`. Whether CBMC can finish a heap-held `Crossing` should have been probed before To build 3 was written.
   - `knowledge: Kani | lock::current_task's thread_local from std::thread::current() reaches catch_unwind; any thread::current() call in a harness crashes Kani 0.68.0.`
6. Fact: Kani | Kani 0.68.0 does not finish a harness that holds a `nikaia_std::lock::Crossing` on the heap (`Box` or `Arc`), while the same value built locally verifies; probe 2026-12-20 at 3a65f2ab.
   Fact: Kani | Bisect a Kani timeout with `cargo kani --verbose` and `grep 'Unwinding loop' | sort | uniq -c`; terse output shows nothing until the end.
7. Fact: Kani | The generated Kani crate can be copied to a scratch dir and given extra `#[kani::proof]` probes; run `cargo kani --target-dir ../kt -Z function-contracts -Z loop-contracts -Z stubbing --harness H` under `ulimit -v 8000000`.
   Fact: Kani | 2026-12-20 at 3a65f2ab: a locally built `Crossing` with access and drop, 0 of 5723 failed; `Arc<std Mutex>` with the Counting allocator, 0 of 470; `Box<Crossing>` dropped, over 200 s.
