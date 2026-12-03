//! **Runs**: what the runtime hands to one thread at a time (#1232, item 5).
//!
//! A run is either a thread's own (on a group's thread: the main line and
//! every task polled there, which may share plain-counted values among
//! themselves) or one moved task (with every task it polls inside itself).
//! A plain count that records the run owning it checks, on every change,
//! that [`current`] is that run; a holder the main line kept back from a
//! moved task then fails at its next use, without waiting for a race.
//!
//! The moved task's run is entered around each of its polls only with the
//! `guard` feature (Nikaia's test builds); without it [`current`] is always
//! the thread's own run and a poll costs nothing more.

#[cfg(loom)]
use loom::thread_local;
#[cfg(not(loom))]
use std::thread_local;

use core::cell::Cell;

/// One run, by identity. Two runs alive at once never compare equal; a run
/// that ended may share its identity with a later one, which can hide a
/// trip but never raise a false one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RunId(usize);

#[cfg(not(loom))]
thread_local! {
    /// This thread's own run: its identity is this slot's address.
    static OWN: u8 = const { 0 };
    /// The moved task polled on this thread now, 0 where none is.
    static MOVED: Cell<usize> = const { Cell::new(0) };
}

// Loom's `thread_local!` takes no `const` initializer.
#[cfg(loom)]
thread_local! {
    static OWN: u8 = 0;
    static MOVED: Cell<usize> = Cell::new(0);
}

/// The run that polls now on this thread.
pub fn current() -> RunId {
    let moved = MOVED.with(Cell::get);
    if moved != 0 {
        return RunId(moved);
    }
    RunId(OWN.with(|own| own as *const u8 as usize))
}

/// A moved task's run, named by the address of its shared state (never
/// that of a thread's slot, which lives elsewhere).
pub(crate) fn of_task(address: usize) -> RunId {
    RunId(address)
}

/// While alive, `run` is the current run of this thread.
#[cfg_attr(not(feature = "guard"), allow(dead_code))]
pub(crate) struct Entered(usize);

#[cfg_attr(not(feature = "guard"), allow(dead_code))]
pub(crate) fn enter(run: RunId) -> Entered {
    Entered(MOVED.with(|moved| moved.replace(run.0)))
}

impl Drop for Entered {
    fn drop(&mut self) {
        let before = self.0;
        MOVED.with(|moved| moved.set(before));
    }
}
