Result: partial
Files: crates/nikaia-std/src/lock.rs
Commit: Kani mode: a crossing lock's door asks no thread id under cfg(kani) (ADR-proof-kani-v1 D4, ADR-platform-layer-v1)
Body: `lock::current_task` reads `WHO`, a thread_local built from `std::thread::current().id()`, which registers std's thread-end clean-up and reaches `catch_unwind`, so Kani 0.68.0 ICEs (intrinsics.rs:243) on any harness through `Crossing::access` even with `rt::caught`'s cfg(kani) arm; under cfg(kani) a harness runs on one thread, so `current_task` is 1 and `WHO` is left out. `rt/exec.rs`'s `HERE` also calls `thread::current()` but only the executor reaches it.
Part: #4167
Tests: before the fix the generated harness `__nikaia_kani_bumped` (a Tally{pair: SharedMut[(i64,i64)]} crossing to a task in main) ICEd at intrinsics.rs:243; after it, a stack `Crossing::new((1i64,2i64))` + `access(|&both| both.0)` + drop harness in the generated kani crate: 0 of 5723 failed, through `rt::caught`; kani_mode_off_writes_the_same_rust ok (--both-settings); cargo clippy -p nikaia-std clean
Gate: green
Deviation: the To build 3 test is not committed: its harness does not finish (Found below); the ICE-with-catch_unwind demonstration was not re-run, since the ICE before this fix already shows it on the same harness
Found: a crossing SharedMut is always `Arc<lock::Crossing<T>>`, and Kani 0.68.0 (CBMC 6.11.0) does not finish any harness that holds a Crossing on the heap: in the kani crate of a program using nikaia_std, `#[kani::proof] fn p() { let c = Box::new(nikaia_std::lock::Crossing::new((1i64, 2i64))); drop(c); }` runs past 200 s (timeout 124), `Box::new(...)` + `c.access(|&both| both.0)` + `forget` past 200 s, the `Arc::new(...)` + access form past 600 s and out of memory at 8 GB (also with --default-unwind 3, CBMC status 6), its trace spins in std futex `Mutex::lock_contended` (588 iterations in 150 s); the same Crossing on the stack verifies (0 of 5723 failed) and `Arc::new(std::sync::Mutex::new(3))` verifies (0 of 470), so it should verify as the stack form does (ADR-proof-kani-v1 D8: a proved function's harness is verified); cause suspected: CBMC loses constant values of task-block's `Block`/`Housed` once copied into a heap object, so `Crossing`'s Mutex state and the Block's drop paths turn symbolic (settle by a --verbose CBMC run of the Box form, watching which loops unwind)
Changelog: Kani mode: a harness through a crossing SharedMut's door no longer reaches `catch_unwind` through the runtime's thread id (#4167)
Issue: ok; To build 3 asks a harness through rt::caught, and the only harnessable path there is a crossing lock, which every program holds in an Arc
Comment: #4167 rt::caught's cfg(kani) arm and lock::current_task's (this run) leave no catch_unwind on the crossing-lock path; the test waits only for CBMC to finish a heap-held Crossing (filed from this run's Found)
Friction: kani's terse output hides which loop CBMC unwinds; each bisect probe of the generated crate costs 3-10 minutes
Reviewed: b63968340a513f25346e480e6df40eb3627939307975a6acc8357b3ae60073e7
Pushed: local 3a65f2aba2cb046e729754ccb9597151279381b9
Disk freed: scratch kani targets removed; target/nikaia-project-tests 1.7G, disk 28G free of 252G, new cache entry rlib/4f5e82b2 393 MB
Supervisor: 2026-12-20, partial accepted; the Found is filed as #4284, To build 3 of #4167 waits for it.
Needs: #4284
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4284
