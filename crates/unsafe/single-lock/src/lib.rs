//! **A lock that is never waited on** (ADR-proof-kani-v1 D4 amendment 10):
//! a value behind a flag, with `std::sync::Mutex`'s `lock` surface. Locking
//! it while it is held is a panic, not a wait.
//!
//! `nikaia_std` takes it for its runtime's locks under `cfg(kani)`, where no
//! second thread runs (amendment 5): a held lock is then never let go by
//! anyone else, and Rust std's futex lock costs CBMC its verdict. The flag is
//! atomic, so the type is sound on any number of threads, which is what Miri
//! checks here; it is only fast and simple, not fair or blocking. Its
//! results are std's (`LockResult`, `TryLockResult`), never poisoned, so a
//! caller of std's lock compiles against it unchanged.

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LockResult, TryLockError, TryLockResult};

/// A value behind a flag: [`Mutex::lock`] takes it, the guard's drop gives it
/// back. A second `lock` while the first guard lives panics.
pub struct Mutex<T: ?Sized> {
    held: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: the value is reached only through a `MutexGuard`, and a guard is
// made only by the thread whose `compare_exchange` turned `held` from false to
// true; the guard's drop stores false with `Release` after the last use, and
// the next taker's `Acquire` orders that use before its own. So at most one
// thread reaches the value at a time, as with `std::sync::Mutex`, whose
// bounds these are.
unsafe impl<T: ?Sized + Send> Sync for Mutex<T> {}

impl<T> Mutex<T> {
    /// A lock no one holds, over `value`.
    pub const fn new(value: T) -> Self {
        Mutex {
            held: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    /// The value, the lock gone; always `Ok`.
    pub fn into_inner(self) -> LockResult<T> {
        Ok(self.value.into_inner())
    }
}

impl<T: ?Sized> Mutex<T> {
    /// The guard of the value, or `WouldBlock` while another guard lives.
    pub fn try_lock(&self) -> TryLockResult<MutexGuard<'_, T>> {
        match self
            .held
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
        {
            Ok(_) => Ok(MutexGuard { lock: self }),
            Err(_) => Err(TryLockError::WouldBlock),
        }
    }

    /// The guard of the value, always `Ok`. **Panics** while another guard
    /// lives: on one thread that guard would never be let go.
    pub fn lock(&self) -> LockResult<MutexGuard<'_, T>> {
        match self.try_lock() {
            Ok(guard) => Ok(guard),
            Err(_) => panic!("a lock taken while it is held"),
        }
    }

    /// The value, through the only reference to the lock; always `Ok`.
    pub fn get_mut(&mut self) -> LockResult<&mut T> {
        Ok(self.value.get_mut())
    }
}

impl<T: Default> Default for Mutex<T> {
    fn default() -> Self {
        Mutex::new(T::default())
    }
}

impl<T: ?Sized> std::fmt::Debug for Mutex<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Mutex { .. }")
    }
}

/// The holder of a [`Mutex`]'s value; dropping it lets the lock go.
pub struct MutexGuard<'a, T: ?Sized> {
    lock: &'a Mutex<T>,
}

// SAFETY: a guard hands out `&T` through `&self`, so sharing the guard shares
// the value, which `T: Sync` allows (the bound of std's guard).
unsafe impl<T: ?Sized + Sync> Sync for MutexGuard<'_, T> {}

impl<T: ?Sized> Deref for MutexGuard<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: this guard is the only one (see `Sync for Mutex`), and it
        // lends the value no longer than itself.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T: ?Sized> DerefMut for MutexGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: as in `deref`; `&mut self` makes this the only borrow
        // through the guard.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T: ?Sized> Drop for MutexGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.held.store(false, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::Mutex;
    use std::sync::Arc;

    #[test]
    fn a_guard_reads_and_writes_and_lets_go() {
        let lock = Mutex::new(Vec::new());
        lock.lock().unwrap().push(1);
        lock.lock().unwrap().push(2);
        assert_eq!(*lock.lock().unwrap(), [1, 2]);
        assert_eq!(lock.into_inner().unwrap(), [1, 2]);
    }

    #[test]
    fn a_held_lock_is_not_taken_again() {
        let lock = Mutex::new(0);
        let guard = lock.lock().unwrap();
        assert!(lock.try_lock().is_err());
        drop(guard);
        assert!(lock.try_lock().is_ok());
    }

    #[test]
    #[should_panic(expected = "a lock taken while it is held")]
    fn locking_a_held_lock_panics() {
        let lock = Mutex::new(0);
        let _guard = lock.lock();
        let _again = lock.lock();
    }

    #[test]
    fn threads_that_take_turns_see_each_others_writes() {
        let lock = Arc::new(Mutex::new(0u64));
        let threads: Vec<_> = (0..4)
            .map(|_| {
                let lock = Arc::clone(&lock);
                std::thread::spawn(move || {
                    let mut done = 0;
                    while done < 50 {
                        if let Ok(mut guard) = lock.try_lock() {
                            *guard += 1;
                            done += 1;
                        } else {
                            std::thread::yield_now();
                        }
                    }
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(*lock.lock().unwrap(), 200);
    }

    #[test]
    fn a_default_lock_holds_the_default() {
        let mut lock: Mutex<Vec<u8>> = Mutex::default();
        lock.get_mut().unwrap().push(7);
        assert_eq!(*lock.lock().unwrap(), [7]);
    }
}
