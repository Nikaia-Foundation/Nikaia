# single-lock

A lock that is never waited on: a value behind an atomic flag, with
`std::sync::Mutex`'s `lock` surface and results (`LockResult`,
`TryLockResult`, never poisoned). Taking it while it is held panics instead
of waiting. No dependencies.

```rust
static COUNT: single_lock::Mutex<u64> = single_lock::Mutex::new(0);
*COUNT.lock().unwrap() += 1;
```

`nikaia-std` takes it for its runtime's own locks under `cfg(kani)`
(`rt::sync`, [ADR-proof-kani-v1](../../../docs/specification/adr/adr-proof-kani-v1.md)
D4 amendment 10). Kani starts no second thread (amendment 5), so a lock is
never contended there, and a lock held twice would be held for ever: a
panic is Kani's failed check. Rust std's futex lock costs CBMC its verdict
(its wait reads the clock and builds an `io::Error`), this one is a flag.
Without `cfg(kani)` the runtime keeps std's locks.

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `unsafe impl Sync for Mutex<T>` (`T: Send`) | the value reached from any thread | a guard is made only by the thread whose `compare_exchange` turned the flag from false to true (`Acquire`); the guard's drop stores false (`Release`) after its last use, so at most one thread reaches the value at a time and each use is ordered after the one before, std's bounds |
| `unsafe impl Sync for MutexGuard<T>` (`T: Sync`) | a guard shared between threads | a shared guard hands out only `&T`, which `T: Sync` allows |
| `MutexGuard::deref`, `deref_mut` | the value through the cell | the guard is the only one while it lives (above), and it lends the value no longer than itself; `deref_mut` takes `&mut self` |

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

The tests write and read through guards, see a held lock refused and a
second `lock` panic, and let four threads take turns by `try_lock`, each
adding to one counter: Miri sees no data race, since the flag orders them.
`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
