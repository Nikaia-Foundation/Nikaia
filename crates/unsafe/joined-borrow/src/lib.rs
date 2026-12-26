//! **A task's body with the lifetime of what it borrows erased**, where the
//! caller has proved that the borrow ends where the task is waited for: at
//! its join, or at the end of the block that holds it (ADR-async-v7 D8,
//! ADR-218 D1).
//!
//! The caller is the Nikaia compiler's generated code, at the start of a
//! bound task of `async e` whose rest a cell of its block keeps
//! (`nikaia_std::task::Rest`). Safe Rust cannot end a borrow at a point known
//! only at run time: the cell may still hold the task at the block's end, so
//! it names the borrow's lifetime up to there, and a main-line write after
//! the task's join is refused although the task is gone. The checker's D8
//! window (NK2104) refuses every main-line change or move of a binding the
//! task names while the task can run; this crate holds the one operation
//! that proof licenses.
//!
//! Every `unsafe` in this crate, and the argument for it, is listed in
//! `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]
#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use core::future::Future;
use core::pin::Pin;

/// A task's future, boxed, with no lifetime of what it borrows.
pub type Task<R> = Pin<Box<dyn Future<Output = R>>>;

/// A task's body, boxed, with no lifetime of what it borrows: called once,
/// it makes the [`Task`].
pub type Body<R> = Box<dyn FnOnce() -> Task<R>>;

/// `body`, with the lifetime `'b` of what it borrows erased.
///
/// # Safety
///
/// The returned body, and the future it makes, are dropped before anything
/// they borrow for `'b` is changed, moved or dropped, and are not used after
/// that. The generated code upholds it so: the cell that holds the task is
/// declared after every binding the task names, so it is dropped first; the
/// task is dropped at its join, at the cell's drain at the end of its block,
/// or with the cell where the block is left early; and the checker refuses
/// every change or move of a binding the task names until then
/// (ADR-async-v7 D8).
pub unsafe fn erase<'b, R, F>(body: impl FnOnce() -> F + 'b) -> Body<R>
where
    F: Future<Output = R> + 'b,
{
    let made: Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = R> + 'b>> + 'b> =
        Box::new(move || -> Pin<Box<dyn Future<Output = R> + 'b>> { Box::pin(body()) });
    // SAFETY: both types are the same box of the same trait object, apart
    // from the lifetime bounds; a vtable does not depend on lifetimes, so the
    // layout is the same (`std::thread::Builder::spawn_unchecked` erases a
    // closure's lifetime the same way). That nothing borrowed for `'b` is
    // used after `'b` ends is the caller's guarantee.
    unsafe {
        core::mem::transmute::<
            Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = R> + 'b>> + 'b>,
            Body<R>,
        >(made)
    }
}

/// A task's body that runs on another thread, boxed, with no lifetime of
/// what it borrows.
pub type Sent<R> = Box<dyn FnOnce() -> R + Send>;

/// `body`, a task's body for another thread, with the lifetime `'b` of what
/// it borrows erased (ADR-async-v7 D20, #3042).
///
/// # Safety
///
/// The returned body has been called and has returned, or has been dropped,
/// before anything it borrows for `'b` is changed, moved or dropped. The
/// generated code upholds it so: it hands the body to
/// `nikaia_std::task::on_pool_lent` at once, whose handle waits for the body
/// to end where it is dropped (its value read, or the stretch left by a
/// crash or a cancel); the handle lives in the task's group, which ends
/// before the bindings the task names; and the checker refuses every change
/// or move of a binding the task names until its join (D8).
pub unsafe fn erase_sent<'b, R>(body: impl FnOnce() -> R + Send + 'b) -> Sent<R> {
    let made: Box<dyn FnOnce() -> R + Send + 'b> = Box::new(body);
    // SAFETY: both types are the same box of the same trait object, apart
    // from the lifetime bound; a vtable does not depend on lifetimes, so the
    // layout is the same. That nothing borrowed for `'b` is used after `'b`
    // ends is the caller's guarantee.
    unsafe { core::mem::transmute::<Box<dyn FnOnce() -> R + Send + 'b>, Sent<R>>(made) }
}

#[cfg(test)]
mod tests {
    extern crate std;

    use super::*;
    use core::task::{Context, Poll, Waker};
    use std::vec;
    use std::vec::Vec;

    /// Polls `task` once.
    fn poll<R>(task: &mut Task<R>) -> Poll<R> {
        let mut cx = Context::from_waker(Waker::noop());
        task.as_mut().poll(&mut cx)
    }

    /// A future that is pending once, then ready.
    struct Pause(bool);

    impl Future for Pause {
        type Output = ();
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
            if self.0 {
                return Poll::Ready(());
            }
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }

    #[test]
    fn a_joined_task_lets_the_owner_change_what_it_read() {
        let mut items = vec![1, 2, 3];
        let count = {
            let read = &items;
            // SAFETY: the task is joined and dropped below, before `items`
            // is changed.
            let body = unsafe { erase(move || async move { read.iter().sum::<i64>() }) };
            let mut task = body();
            let Poll::Ready(sum) = poll(&mut task) else {
                panic!("a task that never pauses ends at its first poll");
            };
            drop(task);
            sum
        };
        items.push(4);
        assert_eq!((count, items.len()), (6, 4));
    }

    #[test]
    fn a_task_pending_at_its_pause_is_dropped_before_the_change() {
        let mut items: Vec<i64> = vec![1, 2, 3];
        {
            let read = &items;
            // SAFETY: the task is dropped, pending, before `items` changes.
            let body = unsafe {
                erase(move || async move {
                    Pause(false).await;
                    read.len()
                })
            };
            let mut task = body();
            assert!(poll(&mut task).is_pending());
            drop(task);
        }
        items.clear();
        assert!(items.is_empty());
    }

    #[test]
    fn a_body_never_called_is_dropped_with_its_borrow() {
        let mut text = std::string::String::from("kept");
        {
            let read = &text;
            // SAFETY: the body is dropped uncalled before `text` changes.
            let body = unsafe { erase(move || async move { read.len() }) };
            drop(body);
        }
        text.push('!');
        assert_eq!(text, "kept!");
    }

    #[test]
    fn a_task_changes_what_it_borrows_mutably_until_it_is_joined() {
        let mut total = 0;
        {
            let into = &mut total;
            // SAFETY: the owner reads `total` only after the task's drop.
            let body = unsafe {
                erase(move || async move {
                    Pause(false).await;
                    *into += 5;
                })
            };
            let mut task = body();
            assert!(poll(&mut task).is_pending());
            assert!(poll(&mut task).is_ready());
            drop(task);
        }
        assert_eq!(total, 5);
    }

    #[test]
    fn a_body_sent_to_a_thread_reads_until_it_is_joined() {
        let mut items = vec![1, 2, 3];
        {
            let read = &items;
            // SAFETY: the thread is joined before `items` changes.
            let body = unsafe { erase_sent(move || read.len()) };
            let len = std::thread::spawn(body).join().unwrap_or(0);
            assert_eq!(len, 3);
        }
        items.push(4);
        assert_eq!(items, vec![1, 2, 3, 4]);
    }
}
