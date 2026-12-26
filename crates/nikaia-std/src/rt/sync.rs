//! **The runtime's own locks, named once** (ADR-proof-kani-v1 D4 amendment
//! 10, a platform arm per ADR-platform-layer-v1): every `Mutex`, its guard
//! and every `Condvar` of `nikaia_std`'s runtime come from here.
//!
//! Without `cfg(kani)` they are Rust std's types, unchanged (D1). Under
//! `cfg(kani)` no second thread runs (amendment 5), so no lock is contended
//! and no wait is ever woken: a lock is `single_lock`'s value behind a flag,
//! with std's `lock` surface, and taking it while it is held is a failed
//! check; a `Condvar` wait is a failed check too, since on one thread it would
//! never return. Rust std's futex lock reads the clock and builds an
//! `io::Error` on its wait path, which cost CBMC its verdict (#4537, #4558).
//! `Locked[T]`'s shapes (ADR-281, `lock.rs`) are language values and keep
//! their own arms.

#[cfg(not(kani))]
pub(crate) use std::sync::{Condvar, Mutex, MutexGuard};

#[cfg(kani)]
pub(crate) use single_lock::{Mutex, MutexGuard};

/// The `cfg(kani)` arm of [`Condvar`]: nobody to wait for. Ringing it is
/// nothing; waiting on it is a failed check.
#[cfg(kani)]
pub(crate) struct Condvar;

#[cfg(kani)]
impl Condvar {
    pub(crate) const fn new() -> Condvar {
        Condvar
    }

    pub(crate) fn notify_one(&self) {}

    pub(crate) fn notify_all(&self) {}

    pub(crate) fn wait<'a, T>(
        &self,
        _guard: MutexGuard<'a, T>,
    ) -> std::sync::LockResult<MutexGuard<'a, T>> {
        panic!("a wait on one thread, which nothing could end")
    }

    pub(crate) fn wait_timeout<'a, T>(
        &self,
        _guard: MutexGuard<'a, T>,
        _limit: std::time::Duration,
    ) -> std::sync::LockResult<(MutexGuard<'a, T>, std::sync::WaitTimeoutResult)> {
        panic!("a wait on one thread, which nothing could end")
    }
}
