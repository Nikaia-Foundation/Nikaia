# stand-in

A thread's value lent whole to another thread while the thread is blocked,
and taken back after ([ADR-blocking-calls-v1](../../../docs/specification/adr/adr-blocking-calls-v1.md)
D1). No dependencies.

```rust
// SAFETY: this thread touches nothing the queue shares until `back`.
let licence = unsafe { stand_in::Licence::granted() };
let lent = relay.lend(queue, licence);
blocking_call();
let queue = lent.back(|| wake_the_stand_in());
```

The value is a thread's task queue in `nikaia-std` (`rt::exec`). Its tasks
are not `Send`: they may share an `Rc` or a `RefCell` with each other and with
the code that made the blocking call. While the call blocks, that code touches
none of it, so a stand-in thread may run the queue's ready tasks, one thread at
a time, and hand the queue back at its next pause point when the call returns.
The relay's mutex is the hand-over: everything the stand-in did happens before
the thread goes on.

The licence is granted by the code the Nikaia compiler generates, once, in
`main` (`nikaia_std::rt::exec::licensed`): a blocking call it marks is a call
into C or a `std` file call, made with arguments already computed, and Nikaia
code shares a value with a task only through a door, which is never open
across a marked call (the runtime marks nothing while one is). Without the
licence nothing is lent, and a blocking call blocks the thread's tasks, as
before.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `Licence::granted` | the promise itself | the caller promises that a thread which lends touches nothing the lent value shares until it takes it back or drops the `Lent`; a `Lent` forgotten is a value never taken back, which the promise rules out as it rules out touching it |
| `Line::pump`, `pump_erased` | a borrow of the lender's line (`lend_with`), its type erased, used on the stand-in | a `Line` exists only inside `stand_in`, under the mutex, while its value is lent; `back` and `Lent`'s drop clear it under the same mutex, and the `Lent<'a, _>` holds the borrow of the line until then; the licence rules out the lender using the line meanwhile, and out forgetting the `Lent` |
| `unsafe impl Send, Sync for Relay<T>` | a `T` that is not `Send` used from another thread | a `T` gets in only through `lend`, under a licence; every reach of it is under the relay's mutex, one thread at a time, and the mutex orders each thread's use after the one before; the value is dropped on the lender's thread (`back` hands it there, `Lent`'s drop drops it there) |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

The tests lend a value that shares an `Rc` and a `RefCell` with the lender,
change it on a stand-in thread (the counts of the `Rc` too), take it back and
read it: Miri sees no data race, since the mutex orders the two threads. A
lender that wants its value back while the stand-in runs it waits for it. A
line borrowed from the lender's stack, sharing an `Rc` with it, is pumped on
the stand-in and read by the lender after.
`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
