//! **A thread's value lent whole to another thread while the thread is
//! blocked, and taken back after**
//! ([ADR-blocking-calls-v1](../../../docs/specification/adr/adr-blocking-calls-v1.md)
//! D1, [ADR-218](../../../docs/specification/adr/adr-218.md) D4).
//!
//! The value is a thread's task queue. Its tasks are not `Send`: they may
//! share an `Rc` or a `RefCell` with each other and with the code that is
//! blocked. While the thread sits in a blocking call it touches none of
//! that, so another thread (the *stand-in*) may run the queue, one thread at
//! a time, and hand it back when the call returns. The [`Relay`]'s mutex is
//! the hand-over: everything the stand-in did happens before the thread
//! goes on.
//!
//! What no type can say is that the blocked thread really touches nothing
//! the value shares until it takes the value back. That is the caller's
//! promise, made once as a [`Licence`]; every `unsafe` in this crate, and the
//! argument for it, is listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

/// **The promise that makes a lend sound**, made once by whoever can keep it.
#[derive(Clone, Copy, Debug)]
pub struct Licence(());

impl Licence {
    /// The licence to lend under.
    ///
    /// # Safety
    ///
    /// A thread that lends a value with [`Relay::lend`] under this licence
    /// touches nothing that value shares and is not `Send` (an `Rc` it holds
    /// a clone of, a `RefCell` both reach, a thread-local the value's code
    /// reads), from the `lend` until the [`Lent`] it returned is given back
    /// or dropped.
    pub const unsafe fn granted() -> Licence {
        Licence(())
    }
}

/// A place one thread lends a value into while it is blocked, and that one
/// other thread at a time may run it from.
pub struct Relay<T> {
    value: Mutex<Option<T>>,
    /// Set by the lender when it wants the value back; cleared at the lend.
    wanted: AtomicBool,
    /// Set while a stand-in runs the value.
    held: AtomicBool,
    /// How many lends there were: a stand-in that sees the same count twice,
    /// some time apart, knows the lender stayed blocked in between.
    lends: AtomicU64,
}

// SAFETY: a `T` gets into a relay only through `lend`, under a `Licence`,
// whose promise is that the lending thread touches nothing the value shares
// until it takes it back; the mutex lets one thread at a time at the value,
// and orders each thread's use after the one before.
unsafe impl<T> Send for Relay<T> {}
// SAFETY: as `Send`'s: every reach of the `T` is under the mutex.
unsafe impl<T> Sync for Relay<T> {}

impl<T> Default for Relay<T> {
    fn default() -> Self {
        Relay::new()
    }
}

impl<T> Relay<T> {
    pub const fn new() -> Relay<T> {
        Relay {
            value: Mutex::new(None),
            wanted: AtomicBool::new(false),
            held: AtomicBool::new(false),
            lends: AtomicU64::new(0),
        }
    }

    fn slot(&self) -> MutexGuard<'_, Option<T>> {
        self.value
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// **Lend `value`** until the [`Lent`] is given back or dropped.
    pub fn lend(self: &Arc<Self>, value: T, _licence: Licence) -> Lent<T> {
        let mut slot = self.slot();
        self.wanted.store(false, Ordering::SeqCst);
        *slot = Some(value);
        self.lends.fetch_add(1, Ordering::SeqCst);
        drop(slot);
        Lent {
            relay: self.clone(),
            back: false,
        }
    }

    /// The count of lends so far; odd or even says nothing, only a change.
    pub fn lends(&self) -> u64 {
        self.lends.load(Ordering::SeqCst)
    }

    /// Whether a value is lent and not yet wanted back.
    pub fn is_lent(&self) -> bool {
        !self.wanted.load(Ordering::SeqCst) && self.slot().is_some()
    }

    /// **Run the lent value**, where there is one and its lender does not
    /// want it back yet: `None` otherwise. `f` asks [`Wanted::back`] between
    /// its steps, and returns soon once it says so; the lender waits for it.
    pub fn stand_in<R>(&self, f: impl FnOnce(&mut T, &Wanted<'_>) -> R) -> Option<R> {
        let mut slot = self.slot();
        self.held.store(true, Ordering::SeqCst);
        let ran = match slot.as_mut() {
            Some(value) if !self.wanted.load(Ordering::SeqCst) => {
                Some(f(value, &Wanted(&self.wanted)))
            }
            _ => None,
        };
        self.held.store(false, Ordering::SeqCst);
        drop(slot);
        ran
    }
}

/// What the stand-in asks between its steps.
pub struct Wanted<'a>(&'a AtomicBool);

impl Wanted<'_> {
    /// Whether the lender wants the value back.
    pub fn back(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// A lent value, which only the lender can take back.
#[must_use = "a lent value is taken back with `back`"]
pub struct Lent<T> {
    relay: Arc<Relay<T>>,
    /// Whether `back` took the value.
    back: bool,
}

impl<T> Lent<T> {
    /// **Take the value back**, waiting for a stand-in that is running it
    /// to come to its next step. `wake` is called where one is running, after
    /// it has been told, so that a stand-in waiting for something else hears
    /// it: the two stores and two loads are ordered so that either the
    /// stand-in sees the wish before it starts, or this sees it running.
    pub fn back(mut self, wake: impl FnOnce()) -> T {
        self.back = true;
        let relay = &self.relay;
        relay.wanted.store(true, Ordering::SeqCst);
        if relay.held.load(Ordering::SeqCst) {
            wake();
        }
        relay
            .slot()
            .take()
            .expect("a lent value is taken back once")
    }
}

impl<T> Drop for Lent<T> {
    /// Taken back and dropped here, on the lender's thread, where `back` was
    /// not called (an unwind through the blocking call).
    fn drop(&mut self) {
        if self.back {
            return;
        }
        self.relay.wanted.store(true, Ordering::SeqCst);
        drop(self.relay.slot().take());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::sync::Arc;

    /// A value that shares an `Rc` with its lender, run on another thread
    /// while the lender waits, and read by the lender after.
    #[test]
    fn a_value_sharing_an_rc_is_run_by_the_stand_in_and_taken_back() {
        let shared = Rc::new(RefCell::new(0));
        let relay = Arc::new(Relay::<Vec<Rc<RefCell<i32>>>>::new());
        // SAFETY: this thread touches `shared` only after `back`.
        let licence = unsafe { Licence::granted() };
        let lent = relay.lend(vec![shared.clone(), shared.clone()], licence);
        let theirs = relay.clone();
        let stand_in = std::thread::spawn(move || {
            theirs.stand_in(|value, wanted| {
                for item in value.iter() {
                    *item.borrow_mut() += 1;
                }
                let extra = value[0].clone();
                value.push(extra);
                wanted.back()
            })
        });
        assert_eq!(stand_in.join().expect("the stand-in ran"), Some(false));
        let value = lent.back(|| {});
        assert_eq!(value.len(), 3);
        assert_eq!(*shared.borrow(), 2);
        drop(value);
        assert_eq!(Rc::strong_count(&shared), 1);
    }

    /// A value wanted back is not run, and the next lend is.
    #[test]
    fn a_value_wanted_back_is_not_run() {
        let relay = Arc::new(Relay::<Rc<i32>>::new());
        // SAFETY: the value shares nothing.
        let licence = unsafe { Licence::granted() };
        assert_eq!(relay.stand_in(|_, _| ()), None);
        let lent = relay.lend(Rc::new(1), licence);
        assert!(relay.is_lent());
        assert_eq!(relay.lends(), 1);
        assert_eq!(*lent.back(|| {}), 1);
        assert!(!relay.is_lent());
        assert_eq!(relay.stand_in(|_, _| ()), None);
        let lent = relay.lend(Rc::new(2), licence);
        assert_eq!(relay.stand_in(|value, _| **value), Some(2));
        drop(lent);
        assert_eq!(relay.lends(), 2);
    }

    /// The lender that wants its value back while a stand-in runs it wakes
    /// it, and waits for it.
    #[test]
    fn the_lender_waits_for_a_running_stand_in() {
        let relay = Arc::new(Relay::<Rc<RefCell<Vec<i32>>>>::new());
        let shared = Rc::new(RefCell::new(Vec::new()));
        // SAFETY: this thread touches `shared` only after `back`.
        let licence = unsafe { Licence::granted() };
        let lent = relay.lend(shared.clone(), licence);
        let theirs = relay.clone();
        let (started, running) = std::sync::mpsc::channel();
        let (wake, woken) = std::sync::mpsc::channel::<()>();
        let stand_in = std::thread::spawn(move || {
            theirs.stand_in(|value, wanted| {
                value.borrow_mut().push(1);
                started.send(()).expect("the lender listens");
                while !wanted.back() {
                    let _ = woken.recv();
                }
                value.borrow_mut().push(2);
            })
        });
        running.recv().expect("the stand-in started");
        // The stand-in may see the wish and end before the wake comes.
        let value = lent.back(|| {
            let _ = wake.send(());
        });
        assert_eq!(stand_in.join().expect("the stand-in ran"), Some(()));
        assert_eq!(*value.borrow(), vec![1, 2]);
        assert_eq!(*shared.borrow(), vec![1, 2]);
    }
}
