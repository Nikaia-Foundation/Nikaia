//! Message passing: a **bounded** queue between a sender and a receiver
//! ([ADR-149](../../../docs/specification/adr/adr-149.md), Part II 12.5).
//!
//! **Nothing here is a language construct.** Two values and two methods say
//! everything the page's example says, and the tuple `let` that binds them was
//! already built ([ADR-patterns-v1](../../../docs/specification/adr/adr-patterns-v1.md)).
//!
//! **And there is no `unbounded()`** (D5). A capacity is a promise about
//! memory, and this language makes programs say their promises; an unbounded
//! channel is a memory leak with a name and a `send` that never pauses, which
//! is the one thing a program cannot reason about under load. A program that
//! wants *unbounded* writes a large number — and has said it.

use crate::rt::sync::Mutex;
use std::collections::VecDeque;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::task::{Context, Poll, Waker};

/// What the two ends share.
///
/// **A lock and two wakers**, and not one waker each per waiting value: at most
/// one end of this channel waits at a time for any one reason — the sender
/// waits for room, the receiver waits for a value — so what has to be
/// remembered is who to wake rather than a queue of who.
struct Shared<T> {
    inner: Mutex<Waiting<T>>,
    capacity: usize,
    senders: AtomicUsize,
    /// Whether the receiving end is still there: `try_send` answers
    /// `Closed` once it is gone (ADR-wait-order-v1 D5).
    receiving: AtomicBool,
}

struct Waiting<T> {
    /// The values, each with its deep size (ADR-327 D9): taken off the sender's
    /// account at the send, put on the receiver's at the take.
    queue: VecDeque<(T, usize)>,
    /// Whoever is waiting for room.
    sending: Option<Waker>,
    /// Whoever is waiting for a value.
    receiving: Option<Waker>,
}

/// **The sending end.** Handing it into a `spawn` is what
/// [ADR-123](../../../docs/specification/adr/adr-123.md)'s crossing check asks
/// about, and it asks about it there rather than at `send`, because a move is
/// where a value changes threads (D4).
pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

/// **The receiving end.** `recv` hands back a `T?`, and `null` means every
/// sender is gone (D3).
pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
}

/// What a struct that holds an end prints for `Debug` (#2238).
impl<T> std::fmt::Debug for Sender<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("channel::Sender")
    }
}

impl<T> std::fmt::Debug for Receiver<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("channel::Receiver")
    }
}

/// **A channel of `capacity` values** (D1, D5).
///
/// A capacity below one is refused rather than quietly turned into something
/// else: `bounded(0)` is a rendezvous channel, which is a different promise and
/// which no page writes (§4). The stop names the program's line, not this
/// one (ADR-300 D10), so it is `#[track_caller]`.
#[track_caller]
pub fn bounded<T>(capacity: i64) -> (Sender<T>, Receiver<T>) {
    let room = usize::try_from(capacity).unwrap_or(0);
    assert!(
        room > 0,
        "a channel's capacity is at least one; `bounded(0)` is a rendezvous \
         channel, which this language does not have (ADR-149 §4)"
    );
    let shared = Arc::new(Shared {
        inner: Mutex::new(Waiting {
            queue: VecDeque::new(),
            sending: None,
            receiving: None,
        }),
        capacity: room,
        senders: AtomicUsize::new(1),
        receiving: AtomicBool::new(true),
    });
    (
        Sender {
            shared: shared.clone(),
        },
        Receiver { shared },
    )
}

impl<T: crate::block::DeepSize> Sender<T> {
    /// **Put a value in, waiting for room where there is none** (D2).
    ///
    /// A suspension point, which the ledger says by *not* saying `sync` — so a
    /// `sync` body cannot send on a channel and the compiler names the promise
    /// in the way, without a rule about channels. That is what a **bounded**
    /// channel is for: back-pressure is a pause, and a pause is something this
    /// language's ledger already talks about.
    ///
    /// **The value's deep size leaves the sender** (ADR-327 D9): its deep size is taken
    /// once, and its bytes move from the sender's account to the receiver's.
    pub fn send(&self, value: T) -> Sending<'_, T> {
        Sending {
            size: crate::block::deep_size(&value),
            value: Some(value),
            sender: self,
        }
    }
}

/// **What a send that never waits did** ([`Sender::try_send`],
/// ADR-wait-order-v1 D5): a value that did not go in comes back.
pub enum TrySend<T> {
    Sent,
    Full(T),
    Closed(T),
}

impl<T: std::fmt::Debug> std::fmt::Debug for TrySend<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TrySend::Sent => f.write_str("Sent"),
            TrySend::Full(v) => f.debug_tuple("Full").field(v).finish(),
            TrySend::Closed(v) => f.debug_tuple("Closed").field(v).finish(),
        }
    }
}

impl<T: crate::block::DeepSize> Sender<T> {
    /// **Put a value in where there is room, and never wait** (ADR-wait-order-v1
    /// D5): one queue operation, so it is no suspension point and a `sync` body
    /// may call it. A full queue hands the value back as `Full`, a receiver
    /// that is gone as `Closed`; what to do with it is the program's choice.
    pub fn try_send(&self, value: T) -> TrySend<T> {
        let shared = &self.shared;
        if !shared.receiving.load(Ordering::Acquire) {
            return TrySend::Closed(value);
        }
        let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.queue.len() >= shared.capacity {
            return TrySend::Full(value);
        }
        let size = crate::block::deep_size(&value);
        inner.queue.push_back((value, size));
        crate::block::hand_over(size);
        let receiving = inner.receiving.take();
        drop(inner);
        // Outside the lock, as `send` wakes: only a receiver that waits.
        if let Some(waker) = receiving {
            waker.wake();
        }
        TrySend::Sent
    }
}

/// **A send that waits for room** ([`Sender::send`]): the value is moved in
/// once and moved out once, into the queue, with no state machine of an
/// `async fn` around it to carry it from step to step.
#[must_use = "a send does nothing unless it is awaited"]
pub struct Sending<'a, T> {
    sender: &'a Sender<T>,
    /// The value, until it is in the queue.
    value: Option<T>,
    /// Its deep size (ADR-327 D9), taken once.
    size: usize,
}

/// The value is moved out of a send by `&mut`, never reached pinned: a
/// pinned send pins nothing of it.
impl<T> Unpin for Sending<'_, T> {}

impl<T> std::future::Future for Sending<'_, T> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        let send = self.get_mut();
        let shared = &send.sender.shared;
        let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.queue.len() >= shared.capacity {
            inner.sending = Some(context.waker().clone());
            return Poll::Pending;
        }
        inner
            .queue
            .push_back((send.value.take().expect("a value is sent once"), send.size));
        crate::block::hand_over(send.size);
        let receiving = inner.receiving.take();
        drop(inner);
        // Outside the lock: waking may poll, and polling reaches for this
        // channel again. **Only a receiver that waits is woken**, and its
        // waker reaches its executor itself (an alarm of another thread
        // rings the runtime's bell, a pool task's wakes its workers): a
        // receiver that is not waiting polls the queue at its next `recv`,
        // and a bell rung beside the wake would cost a lock, a system call
        // and a poll of every task, a value.
        if let Some(waker) = receiving {
            waker.wake();
        }
        Poll::Ready(())
    }
}

impl<T> Clone for Sender<T> {
    /// **Another sending end of the same channel** (#3189): counted, so the
    /// channel closes only when the last one is gone (D3).
    fn clone(&self) -> Self {
        self.shared.senders.fetch_add(1, Ordering::AcqRel);
        Sender {
            shared: self.shared.clone(),
        }
    }
}

impl<T> Drop for Sender<T> {
    /// **The last sender going away is what closes the channel** (D3), and it
    /// has to wake whoever is waiting — otherwise a `recv` that will never be
    /// answered is a program that never ends.
    fn drop(&mut self) {
        if self.shared.senders.fetch_sub(1, Ordering::AcqRel) != 1 {
            return;
        }
        let receiving = self
            .shared
            .inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .receiving
            .take();
        if let Some(waker) = receiving {
            waker.wake();
        }
        crate::rt::ring_the_bell();
    }
}

impl<T> Drop for Receiver<T> {
    /// **The receiver going away** is what `try_send` answers `Closed` to
    /// (ADR-wait-order-v1 D5); a `send` keeps its behaviour.
    fn drop(&mut self) {
        self.shared.receiving.store(false, Ordering::Release);
    }
}

impl<T> Receiver<T> {
    /// **The next value, or `null` where every sender is gone** (D3).
    ///
    /// Not a failure: a closed channel is the ordinary end of a stream, and
    /// `??` is what reads it (Part I 3.5).
    pub fn recv(&self) -> Receiving<'_, T> {
        Receiving { receiver: self }
    }
}

/// **A receive that waits for a value** ([`Receiver::recv`]).
#[must_use = "a receive does nothing unless it is awaited"]
pub struct Receiving<'a, T> {
    receiver: &'a Receiver<T>,
}

impl<T> std::future::Future for Receiving<'_, T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<T>> {
        let shared = &self.receiver.shared;
        let mut inner = shared.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((value, size)) = inner.queue.pop_front() {
            let sending = inner.sending.take();
            drop(inner);
            // Only a sender that waits for room is woken, by its own
            // waker, as `send` wakes only a receiver that waits.
            if let Some(waker) = sending {
                waker.wake();
            }
            // **The receiver takes the value's deep size** (ADR-327 D9):
            // where it does not fit, the take panics and the task ends
            // `task::Crashed` (decision (c)); the value is the
            // receiver's, and its free counts there.
            crate::block::received(size);
            return Poll::Ready(Some(value));
        }
        // **The queue is read before the sender count**, and that ordering
        // is the correctness: a sender that pushed a value and then went
        // away has already filled the queue, so asking *"is anyone left?"*
        // first would answer **no** about a value that is sitting right
        // there. The same sentence `rt::io::park_for` writes above its own
        // read, one layer up.
        if shared.senders.load(Ordering::Acquire) == 0 {
            return Poll::Ready(None);
        }
        inner.receiving = Some(context.waker().clone());
        Poll::Pending
    }
}

/// **What the two ends of a reply slot share** (ADR-wait-order-v1 D4): the
/// value once it is filled, whether the filling end is gone, and who waits.
struct Slot<T> {
    /// The value with its deep size (ADR-327 D9), until the answer takes it.
    value: Option<(T, usize)>,
    /// The filling end is gone, filled or not.
    done: bool,
    waiting: Option<Waker>,
}

/// **The filling end of a one-shot reply slot** (ADR-wait-order-v1 D4): it
/// travels with a request, and `fill` answers it once, without waiting.
pub struct Reply<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

/// **The waiting end of a one-shot reply slot**: `wait` hands back the
/// value, or `null` where the filling end went away unfilled.
pub struct Answer<T> {
    slot: Arc<Mutex<Slot<T>>>,
}

impl<T> std::fmt::Debug for Reply<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("channel::Reply")
    }
}

impl<T> std::fmt::Debug for Answer<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("channel::Answer")
    }
}

/// **A one-shot reply slot**, its filling end and its waiting end
/// (ADR-wait-order-v1 D4).
pub fn reply<T>() -> (Reply<T>, Answer<T>) {
    let slot = Arc::new(Mutex::new(Slot {
        value: None,
        done: false,
        waiting: None,
    }));
    (Reply { slot: slot.clone() }, Answer { slot })
}

impl<T: crate::block::DeepSize> Reply<T> {
    /// **Answer the slot**: it takes the slot and never waits. The value's
    /// deep size leaves the filler as a send's does (ADR-327 D9).
    pub fn fill(self, value: T) {
        let size = crate::block::deep_size(&value);
        self.slot.lock().unwrap_or_else(|e| e.into_inner()).value = Some((value, size));
        crate::block::hand_over(size);
        // Dropping `self` marks the slot done and wakes the answer.
    }
}

impl<T> Drop for Reply<T> {
    /// **The filling end going away wakes the answer**, filled or not: an
    /// unfilled slot answers `null`, and a wait that nothing would answer is
    /// a program that never ends.
    fn drop(&mut self) {
        let waiting = {
            let mut slot = self.slot.lock().unwrap_or_else(|e| e.into_inner());
            slot.done = true;
            slot.waiting.take()
        };
        if let Some(waker) = waiting {
            waker.wake();
        }
        crate::rt::ring_the_bell();
    }
}

impl<T> Answer<T> {
    /// **The value, or `null` where the slot was dropped unfilled**: a
    /// suspension point (ADR-wait-order-v1 D4).
    pub fn wait(&self) -> Answering<'_, T> {
        Answering { answer: self }
    }
}

/// **A wait for a reply** ([`Answer::wait`]).
#[must_use = "a wait does nothing unless it is awaited"]
pub struct Answering<'a, T> {
    answer: &'a Answer<T>,
}

impl<T> std::future::Future for Answering<'_, T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Option<T>> {
        let mut slot = self.answer.slot.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((value, size)) = slot.value.take() {
            drop(slot);
            // The answer takes the value's deep size (ADR-327 D9), as a
            // receive does.
            crate::block::received(size);
            return Poll::Ready(Some(value));
        }
        if slot.done {
            return Poll::Ready(None);
        }
        slot.waiting = Some(context.waker().clone());
        Poll::Pending
    }
}
