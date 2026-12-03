# moved-task

A pausing task that shares nothing, handed over to the pool as a whole, where
the Nikaia checker has proved it shares nothing with what stays behind
(#1232). No dependencies.

```rust
let (pool, value) = (my_pool(), std::rc::Rc::new(20));
// SAFETY: the task takes every holder of `value` along and borrows nothing.
let (first, join) = unsafe { moved_task::hand_over(async move { *value + 1 }, schedule(&pool)) };
schedule(&pool)(first);           // polled on whichever pool thread takes it
assert_eq!(block_on(join), Ok(21)); // on the group's thread
```

A pausing task of a group is polled on its group's thread (ADR-328 D10): it
may borrow the main line's values and share plain-counted ones (ADR-037 D7)
with its siblings, since nothing else touches them at the same time. A task
that **shares nothing** (it borrows nothing, and every holder of each
plain-counted value it holds is inside it) may instead be polled on any pool
thread, one at a time: every holder of its values travels with it, so no
count is ever on two threads at once. Rust judges this by type, not by
program: the task's future is `!Send` (`Rc`, and nightly's `UniqueRc`, are
`!Send` whatever the program does), so the move is licensed here on the
checker's proof ([ADR-218](../../../docs/specification/adr/adr-218.md) D1,
D4), as `joined-borrow` licenses ADR-async-v7 D8.

| item | what it is |
| :--- | :--- |
| `hand_over(future, schedule)` | the one operation: the task's [`Runnable`] (its first poll, to pass to the pool once the values it takes along are marked) and its `Join` |
| `Runnable` | the right to poll the task once; exactly one exists while it is scheduled, and a wake-up from any thread makes the next |
| `Join` | the group's side: a future of `Result<T, Cancelled>` on the group's thread, and `cancel` (also on drop) |
| `run::current`, `Join::run` | the run that polls now (a thread's own, or a moved task's with the `guard` feature): what the plain count's guard of item 5 compares with the run it records |

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `hand_over` (the license) | an `unsafe fn`: the task's future and its value cross threads although they are `!Send` | the caller's proof (`# Safety`): the future and its value share nothing with code that may run on another thread meanwhile; they borrow nothing, and every holder of each plain-counted value they hold is inside them (none left on the group's thread through a binding kept back, a `keep`, a lock, a `dyn` or a container shared with a sibling). Each thread that then touches them does so alone (the next row), so a plain count is changed by one thread at a time, each change ordered before the next |
| `unsafe impl Send for Moving<F>` | the task's shared state is carried to pool threads, the waker's thread and back | the license above, and the token: only the thread that set `SCHEDULED` out of idle (a `Runnable`, or a cancel that found the task paused) touches the future, until it clears the bit or sets `DONE`; every change of the state word is a compare-and-swap or `fetch_or` with acquire and release, so one holder's polls happen before the next's |
| `poll_once`, `drop_future` | `UnsafeCell` access to the future; `Pin::new_unchecked` | the token is held (above), so no other thread touches the future; it lives in the shared state behind an `Arc`, never moves, and is dropped in place (`*future = None`), which keeps the pin's promise |
| `waker_of` and the four vtable functions | a `RawWaker` over `Arc::into_raw` of the shared state | each waker is one strong hold: clone adds one (`increment_strong_count`), wake and drop give one up (`from_raw`), wake by reference keeps it (`ManuallyDrop`); the shared state outlives every waker |

What would break the license, and the checker refuses to move (#1232's
ADR text): a holder of a plain-counted value left on the group's thread, a
value reached through a `keep`, a lock, a `dyn` or a container shared with a
sibling, and any borrow. A panic in a poll unwinds through the runner with
the token held; the runtime catches it around the future it hands over
(as `nikaia_std::task` catches a pool body's), so the token is never left
half-taken.

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test                       # and --all-features (the `guard` feature)
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
RUSTFLAGS="--cfg loom" LOOM_MAX_PREEMPTIONS=3 cargo test --release --features guard --test loom
```

`tests/handover.rs` runs the hand-over on real threads (natively and under
Miri): a task holding an `Rc` pauses twice, is woken from another thread and
resumes on either pool thread; a paused task cancelled is dropped by the
group at once; a queued one by its runner, unpolled; a runnable dropped
unrun drops the task.

`tests/loom.rs` is the **Loom model** of the hand-over, all interleavings up
to three preemptions: the group's thread, two pool workers and one waker
thread; one task holding a plain-counted value pauses twice, is woken from
outside and may resume on either worker. Loom reports two threads touching
the task's state or the plain count at once (both are its `UnsafeCell`), a
lost wake-up (a deadlock: the group never gets the value), and the
assertions: the value arrives intact and is dropped exactly once; a cancel
while the task runs, is paused or is being woken drops it exactly once; the
moved task never trips the guard; a holder the group kept back trips it in
every interleaving; the group's own values, shared among its own work, never
trip it.

**Why Loom is here.** It is a dev-dependency of the `cfg(loom)` build only
(`[target.'cfg(loom)'.dev-dependencies]`): no build of this crate as a
dependency, and no plain `cargo test`, has it (ADR-218 D1, ADR-002 D1). It is
the one tool that checks every interleaving of the hand-over rather than a
sample, which #1232's decision made the condition of the move.
`scripts/check-unsafe-crates.sh` runs all of the above for every crate under
`crates/unsafe/`, the Loom step for a crate whose manifest names `loom`, and
CI runs that script.
