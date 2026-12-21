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
//!
//! **A line lent with the value** ([`Relay::lend_with`], #4483): the blocked
//! code may be the main line of a task group, whose tasks it keeps itself
//! rather than in the queue. It lends a borrow of that line too, and the
//! stand-in [`Pump`]s it between the queue's rounds, under the same mutex.

#![deny(unsafe_op_in_unsafe_fn)]

use std::marker::PhantomData;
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
    /// or dropped. A line lent with [`Relay::lend_with`] counts as shared
    /// the same way, and its [`Lent`] is given back or dropped, never
    /// forgotten, before the borrow of the line ends.
    pub const unsafe fn granted() -> Licence {
        Licence(())
    }
}

/// **What the blocked code keeps besides the value** and the stand-in
/// runs too: the tasks a group's main line keeps (#4483).
pub trait Pump {
    /// Run what is due; whether anything is left to run.
    fn pump(&self) -> bool;
}

/// A borrow of a lent [`Pump`] with its type erased, so a relay of one value
/// type takes lines of any.
#[derive(Clone, Copy)]
struct Erased {
    data: *const (),
    pump: unsafe fn(*const ()) -> bool,
}

/// [`Pump::pump`] of the `P` that `data` points to.
///
/// # Safety
///
/// `data` points to a live `P`, which nothing else uses meanwhile.
unsafe fn pump_erased<P: Pump>(data: *const ()) -> bool {
    // SAFETY: the caller's promise.
    unsafe { (*data.cast::<P>()).pump() }
}

/// **The lent line**, as the stand-in sees it while it runs the value.
pub struct Line<'s>(Erased, PhantomData<&'s ()>);

impl Line<'_> {
    /// Run what is due on the line; whether anything is left to run.
    pub fn pump(&self) -> bool {
        // SAFETY: a `Line` exists only inside `Relay::stand_in`, under the
        // mutex, while the value it came with is lent and not taken back;
        // the `Lent` holds the borrow of the line until then, and the
        // licence rules out its lender using the line meanwhile.
        unsafe { (self.0.pump)(self.0.data) }
    }
}

/// The value lent and the line lent with it.
struct Slot<T> {
    value: Option<T>,
    line: Option<Erased>,
}

/// A place one thread lends a value into while it is blocked, and that one
/// other thread at a time may run it from.
pub struct Relay<T> {
    value: Mutex<Slot<T>>,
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
            value: Mutex::new(Slot {
                value: None,
                line: None,
            }),
            wanted: AtomicBool::new(false),
            held: AtomicBool::new(false),
            lends: AtomicU64::new(0),
        }
    }

    fn slot(&self) -> MutexGuard<'_, Slot<T>> {
        self.value
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// **Lend `value`** until the [`Lent`] is given back or dropped.
    pub fn lend(self: &Arc<Self>, value: T, licence: Licence) -> Lent<'static, T> {
        self.lend_erased(value, None, licence)
    }

    /// **Lend `value` and a borrow of `line`**, which the stand-in pumps
    /// while it runs the value (#4483), until the [`Lent`] is given back or
    /// dropped.
    pub fn lend_with<'a, P: Pump + 'a>(
        self: &Arc<Self>,
        value: T,
        line: &'a P,
        licence: Licence,
    ) -> Lent<'a, T> {
        let erased = Erased {
            data: std::ptr::from_ref(line).cast::<()>(),
            pump: pump_erased::<P>,
        };
        self.lend_erased(value, Some(erased), licence)
    }

    fn lend_erased<'a>(
        self: &Arc<Self>,
        value: T,
        line: Option<Erased>,
        _licence: Licence,
    ) -> Lent<'a, T> {
        let mut slot = self.slot();
        self.wanted.store(false, Ordering::SeqCst);
        slot.value = Some(value);
        slot.line = line;
        self.lends.fetch_add(1, Ordering::SeqCst);
        drop(slot);
        Lent {
            relay: self.clone(),
            back: false,
            line: PhantomData,
        }
    }

    /// The count of lends so far; odd or even says nothing, only a change.
    pub fn lends(&self) -> u64 {
        self.lends.load(Ordering::SeqCst)
    }

    /// Whether a value is lent and not yet wanted back.
    pub fn is_lent(&self) -> bool {
        !self.wanted.load(Ordering::SeqCst) && self.slot().value.is_some()
    }

    /// **Run the lent value**, where there is one and its lender does not
    /// want it back yet: `None` otherwise. `f` asks [`Wanted::back`] between
    /// its steps, and returns soon once it says so; the lender waits for it.
    /// It gets the line lent with the value, if any.
    pub fn stand_in<R>(
        &self,
        f: impl FnOnce(&mut T, Option<&Line<'_>>, &Wanted<'_>) -> R,
    ) -> Option<R> {
        let mut slot = self.slot();
        self.held.store(true, Ordering::SeqCst);
        let slot = &mut *slot;
        let line = slot.line.map(|erased| Line(erased, PhantomData));
        let ran = match slot.value.as_mut() {
            Some(value) if !self.wanted.load(Ordering::SeqCst) => {
                Some(f(value, line.as_ref(), &Wanted(&self.wanted)))
            }
            _ => None,
        };
        self.held.store(false, Ordering::SeqCst);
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

/// A lent value, which only the lender can take back; `'a` is the borrow of
/// the line lent with it.
#[must_use = "a lent value is taken back with `back`"]
pub struct Lent<'a, T> {
    relay: Arc<Relay<T>>,
    /// Whether `back` took the value.
    back: bool,
    line: PhantomData<&'a ()>,
}

impl<T> Lent<'_, T> {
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
        let mut slot = relay.slot();
        slot.line = None;
        slot.value.take().expect("a lent value is taken back once")
    }
}

impl<T> Drop for Lent<'_, T> {
    /// Taken back and dropped here, on the lender's thread, where `back` was
    /// not called (an unwind through the blocking call).
    fn drop(&mut self) {
        if self.back {
            return;
        }
        self.relay.wanted.store(true, Ordering::SeqCst);
        let mut slot = self.relay.slot();
        slot.line = None;
        let value = slot.value.take();
        drop(slot);
        drop(value);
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
            theirs.stand_in(|value, _, wanted| {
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
        assert_eq!(relay.stand_in(|_, _, _| ()), None);
        let lent = relay.lend(Rc::new(1), licence);
        assert!(relay.is_lent());
        assert_eq!(relay.lends(), 1);
        assert_eq!(*lent.back(|| {}), 1);
        assert!(!relay.is_lent());
        assert_eq!(relay.stand_in(|_, _, _| ()), None);
        let lent = relay.lend(Rc::new(2), licence);
        assert_eq!(relay.stand_in(|value, _, _| **value), Some(2));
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
            theirs.stand_in(|value, _, wanted| {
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
    /// A line kept on the lender's stack, sharing an `Rc` with it, is
    /// pumped by the stand-in while the value is lent, and read after.
    #[test]
    fn a_borrowed_line_is_pumped_by_the_stand_in() {
        struct Line {
            ticks: Rc<RefCell<Vec<i32>>>,
        }
        impl Pump for Line {
            fn pump(&self) -> bool {
                let mut ticks = self.ticks.borrow_mut();
                let next = ticks.len() as i32;
                ticks.push(next);
                ticks.len() < 3
            }
        }
        let ticks = Rc::new(RefCell::new(Vec::new()));
        let line = Line {
            ticks: ticks.clone(),
        };
        let relay = Arc::new(Relay::<Rc<RefCell<Vec<i32>>>>::new());
        // SAFETY: this thread touches `ticks` and `line` only after `back`.
        let licence = unsafe { Licence::granted() };
        let lent = relay.lend_with(ticks.clone(), &line, licence);
        let theirs = relay.clone();
        let stand_in = std::thread::spawn(move || {
            theirs.stand_in(|value, line, _| {
                let line = line.expect("a line was lent");
                while line.pump() {}
                value.borrow().len()
            })
        });
        assert_eq!(stand_in.join().expect("the stand-in ran"), Some(3));
        let value = lent.back(|| {});
        assert_eq!(*line.ticks.borrow(), vec![0, 1, 2]);
        drop(value);
        drop(line);
        assert_eq!(Rc::strong_count(&ticks), 1);
        assert_eq!(relay.stand_in(|_, line, _| line.is_some()), None);
    }
}
