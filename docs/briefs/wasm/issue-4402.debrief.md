1. **Most cost.** I built items 1–3 before I knew the issue's probe could pass. Only after the build did a debug trace show the lent queue was empty: `async tick()` is a group task, held in `task::gate::Waiting` inside main's own future, never on `rt::exec`'s queue. Building the unsafe crate, its miri runs and the test race miri found took the rest.
2. **Looked up.** How tasks reach the thread's queue: a group task goes through `Waiting::keep`, a detached one through `TaskHandle::start` into `exec::start`. I also looked up that `nikaia-std` forbids `unsafe` (ADR-218), so new unsafe needs its own crate under `crates/unsafe/` plus a D4 row. And that `io-method = "blocking"` has nothing on the thread to mark: its file operations go to I/O worker threads as futures.
3. **Checks.**
   - Ran: the stand-in crate's `cargo test`, miri, and tree borrows over seeds 0..8; `cargo check`; one build cycle; the probe at pool 1 and 2, then again with a detached task; the old compiler on the new test (it failed there); the three new tests and the rt_, async_ and stepper filters; clippy, `cargo fmt`, pre-push; `nikaia fmt` on scratch copies.
   - Wasted: the probe runs before the trace (the cause showed only with a debug print), and the `nikaia fmt` check, whose differences were all in older lines.
4. **One change.** Make "run the issue's probe with a debug print at the mark, on the smallest change" the first build step when the done-condition is a runtime order. It would have shown `queue=Some(0)` before the whole stand-in was built.
5. **What the issue lacked.**
   - `wrong I7`: item 1 says "the per-thread task state" is one thing to hand over. A group's tasks are held in the main line's future (`task::gate::Waiting`, `Rc` cells borrowed from main's frame), not on `exec::STARTED`.
   - `broke I5`: the probe's expected result (`tick` before `slept` for `async tick()`) was never checked against where that task is held.
   - `rules-gap`: the Limits did not foresee the `unsafe` crate, the door counter in `lock.rs`, or the licence in `emit_entry.nika`.
6. **Traps.**
   - Fact: Async and runtime | `let t = async f()` in `main` is a group task, polled inside main's future by `task::gate::Waiting`; only `async(detached)` (`TaskHandle::start`) reaches `rt::exec`'s queue.
   - Fact: Async and runtime | `nikaia-std` forbids `unsafe` (ADR-218), so a runtime change needing `unsafe` goes in a new `crates/unsafe/<name>` crate with its own `Cargo.lock`, miri tests and an adr-218 D4 row.
   - Fact: Core | `nikaia fmt --check` on `emit_core_calls.nika` and `emit_entry.nika` already lists indentation differences in older lines, so diff a scratch copy and judge only your own hunks.
7. **Next builder in this area.**
   - Fact: Async and runtime | Stand-in: `crates/nikaia-std/src/rt/exec.rs` (`Queue`, `blocking()`, `lend`, `stand_in_loop`) and `crates/unsafe/stand-in/src/lib.rs` (`Relay`, `Lent`); probe `NIKAIA_RUNTIME_CONFIG=<toml with user-pool = 1> nikaia run probe.nika`. Measured 2026-12-20 at be8bc5bd: a detached task prints `tick` before `slept` at pool 1, while a group task still prints `slept` first.
