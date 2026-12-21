Result: done
Files: crates/unsafe/stand-in/src/lib.rs crates/unsafe/stand-in/README.md crates/nikaia-std/src/rt/exec.rs crates/nikaia-std/src/task/gate.rs crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/rt_a_blocking_call_lets_the_group_run.nika tests/compiler/tests/rt_a_blocking_call_lets_the_group_run.stdout tests/compiler/tests/rt_no_stand_in_while_a_door_is_open.nika tests/compiler/tests/rt_no_stand_in_while_a_door_is_open.stdout
Commit: A blocking call lends the group's main line to the stand-in, which runs its tasks (ADR-blocking-calls-v1 D1)
Body: stand-in crate: `Pump` trait, `Relay::lend_with(value, &line, licence)`, `Lent<'a, T>` holds the line's borrow, `stand_in`'s callback gets the lent `Line` (pumped under the mutex; licence doc and README unsafe table extended, unit test with an Rc-sharing line). exec.rs: `blocking_in(&Waiting) -> Blocking<'a>` lends the queue and the line (also when the queue is empty but a group task is live); the stand-in pumps the line after each round until it is wanted back or nothing is left. gate.rs: `Waiting` keeps the waker it was last pumped with; `Line::live`/`Line::waker` walk the outer lines; `impl stand_in::Pump for Waiting` pumps as at a pause (a bell waker where the line was never pumped). Emitter: an extern call on a gated line writes `blocking_in(&{group}_waiting)`, elsewhere `blocking()` as before; closures and task bodies have no line, so no `&Waiting` is captured.
Fixes: #4483, #4402
Tests: new rt_a_blocking_call_lets_the_group_run green both settings, FAILED on unfixed 705bed6ff (pool one printed `slept tick`); rt_no_stand_in_while_a_door_is_open (now with a group task of main open across the door) green; --filter rt_ 175 passed, task_ 105 passed; stand-in cargo test + clippy + miri (stacked and tree borrows) green via check-unsafe-crates.sh; clippy -D warnings clean; lower-std fixpoint held
Gate: green
Deviation: the emitter (emit_core_calls.nika and its lowered file) changed beyond the issue's file list: the blocked line's `Waiting` is in scope only at the emitted call site, so `blocking_in(&line)` is written there; no language or checker change, thread_bound untouched
Found: none
Needs: none
Changelog: A blocking call lets the group's tasks run: while main's line sits in a C call, the stand-in also polls the due tasks of the line's gated group (and the groups around it) and starts the waiting ones, so a task of main's own group runs during the call; no stand-in still while a door is open.
Issue: met I1-I13, except that its file limits left out the emitter (emit_core_calls.nika), the only place that knows the blocked line's `Waiting` at the call; the change needed it
Owner: none
Comment: #557 Rust added for #4483 (std runtime, spec-first exception #983): stand-in crate `Pump`/`Line`/`lend_with` (one new unsafe: the erased line pointer, README table), exec.rs `blocking_in` and line pumping in `stand_in_for`, gate.rs `Waiting.waker`, `Line::live`/`waker`, `impl Pump for Waiting`
Comment: #4483 open edge: the `std::fs` disk calls mark themselves inside std Rust with `blocking()`, so on a group's line they lend the queue but not the line; their group tasks wait for the call as before
Friction: none
Disk freed: none (cache 1.8G, / 19G free of 252G; no new cache entry over 100 MB; scratch /tmp/s4483 removed)
Reviewed: a8261376782149a46734a3e87495fe07d09caf84ad90b2cd16aa7012b9b2e6e6
Pushed: local e6b66ed64ac60abc9f5c306b8b93f09d857c8098
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
