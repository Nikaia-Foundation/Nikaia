//! When the executor should look again, where what it is waiting for is a time.
//!
//! **Every other `Pending` in this runtime is waiting for a completion**, and
//! the park is how the thread waits for one. A `sleep`
//! ([ADR-150](../../../../docs/specification/adr/adr-150.md)) is waiting for
//! nothing at all — the clock is not something a worker posts — so the park
//! would answer *there is nothing outstanding* and the executor would spin or
//! call it a defect.
//!
//! So a sleeping future leaves the time it wants here, and the park takes the
//! nearest of them as its bound. One cell and not a queue: what the executor
//! needs is the **earliest**, every pending future is polled once a round, and
//! a future that is still pending leaves its time here again — so the cell is
//! rebuilt each round rather than kept in step with a set of registrations
//! nobody would remove from.

use std::cell::Cell;
use std::time::Instant;

thread_local! {
    /// The earliest time anything on this thread asked to be looked at again,
    /// since the executor last read it.
    static EARLIEST: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// *Poll me again no later than this.*
///
/// Called from a future's `poll`, which is always on the thread whose executor
/// will read it — so a thread-local is the whole of the bookkeeping.
pub fn wake_at(when: Instant) {
    EARLIEST.with(|earliest| {
        let soonest = match earliest.get() {
            Some(already) if already <= when => already,
            _ => when,
        };
        earliest.set(Some(soonest));
    });
}

/// The earliest time asked for since this was last called, and clear it.
///
/// **Take rather than read**, because the answer is only good for the round it
/// was collected in: a future that is still sleeping asks again on its next
/// poll, and one that has finished should not keep the executor awake.
pub fn taken() -> Option<Instant> {
    EARLIEST.with(|earliest| earliest.take())
}

/// Whether anything on this thread has asked for a time since the executor
/// last read it - an armed timer, for
/// [ADR-263](../../../../docs/specification/adr/adr-263.md) D2.
pub fn armed() -> bool {
    #[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
    if EARLIEST_HOST.with(|earliest| earliest.get().is_some()) {
        return true;
    }
    EARLIEST.with(|earliest| earliest.get().is_some())
}

thread_local! {
    /// Whether a future on this thread pended on I/O, storing no waker, since
    /// this was last taken.
    static UNTOLD: Cell<bool> = const { Cell::new(false) };
}

/// **A future pends on I/O and stores no waker** (`rt::io`'s reads and
/// replies): the executor polls again once the I/O count moves. A task that
/// runs in place (#3251) is polled at every wake only where its last poll
/// left this, so a sleeping one is not polled for another's wake.
pub fn untold() {
    UNTOLD.with(|untold| untold.set(true));
}

/// Whether [`untold`] was called since this was last called, and clear it.
pub fn took_untold() -> bool {
    UNTOLD.with(|untold| untold.replace(false))
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
thread_local! {
    /// [`EARLIEST`] on `wasm32-unknown`, in the host's monotonic milliseconds:
    /// the target has no `Instant` (#4291), so a sleep there leaves its
    /// deadline as a reading of `host_clock::monotonic()` (#4292).
    static EARLIEST_HOST: Cell<Option<f64>> = const { Cell::new(None) };
}

/// [`wake_at`] on `wasm32-unknown`: *poll me again no later than this reading
/// of the host's monotonic clock* (#4292).
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub fn wake_at_host(millis: f64) {
    EARLIEST_HOST.with(|earliest| {
        let soonest = match earliest.get() {
            Some(already) if already <= millis => already,
            _ => millis,
        };
        earliest.set(Some(soonest));
    });
}

/// [`taken`] on `wasm32-unknown`: the earliest host reading asked for, and
/// clear it (#4292).
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub fn taken_host() -> Option<f64> {
    EARLIEST_HOST.with(|earliest| earliest.take())
}
