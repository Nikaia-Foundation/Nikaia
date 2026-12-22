//! The I/O threads, and the boundary that keeps user code off them.
//!
//! [ADR-303](../../../../docs/specification/adr/adr-303.md) D4 starts one of
//! these before the first statement the user wrote, so that an operation costs
//! no thread wake-up. [ADR-037](../../../../docs/specification/adr/adr-037.md)
//! D2 says whose thread it is: *the compiler's*, not the user's - which is the
//! only reason it may exist at `user-pool = 1` at all.
//!
//! ## Where that boundary is, in the code
//!
//! It is [`Op`]. A worker's inbox is a channel of `Op`, `Op` is a **closed
//! enum private to `crate::rt`**, and no variant of it carries a closure, a
//! `Box<dyn FnOnce>` or anything else a program could put its own code into.
//! So "nothing the user wrote runs on the I/O thread" is not a convention that
//! review has to keep: outside this module there is no way to name a value the
//! channel accepts.
//!
//! The other direction is checked at run time, cheaply: [`on_io_worker`] is
//! true only inside a worker's loop, and every public entry point of
//! [`crate::rt::io`] asserts it is false. A `std` function that ended up being
//! called from a worker would be a `std` bug, and it says so rather than
//! deadlocking.

use crate::rt::sync::Mutex;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

/// What a worker may be asked to do.
///
/// Not `pub`: see the module comment. This enum *is* the user-code boundary,
/// and it stays a closed list of operations `std` performs on the program's
/// behalf.
///
/// **Readiness used to be one of these and is not any more** (0.0.165): a
/// worker **blocked** in the poller for the whole of a wait, and `io-workers`
/// is `1` by default, so a wait that had not answered blocked every other wait
/// in the process. It is a registration on one shared poller now
/// ([`super::readiness`]), and nothing here occupies a thread while it waits
/// for something that has not happened.
pub(super) enum Op {
    /// A whole file, read on the worker thread with ordinary blocking calls -
    /// D3's fallback, for the machine that has no completion queue.
    Read {
        named: crate::fs::NamedBuf,
        reply: Sender<io::Result<Vec<u8>>>,
    },
    /// **A file that is not a regular file, read on the descriptor the
    /// caller already opened** `O_NONBLOCK` (#3398): a FIFO's read side kept
    /// open from the caller's `stat` to the end of the read, so no writer can
    /// meet a moment with no reader, lose its bytes and leave a second `open`
    /// waiting for a partner that has come and gone.
    #[cfg(target_os = "linux")]
    ReadOpened {
        file: std::fs::File,
        reply: Sender<io::Result<Vec<u8>>>,
    },
    /// All of standard input, read on the worker thread
    /// ([ADR-121](../../../../docs/specification/adr/adr-121.md) D4).
    ///
    /// **Not a second read shape**, which is that decision's own words: a stream
    /// has no size to `stat` and nothing to put on the ring, so this is the
    /// blocking read standard input always had - moved off the thread the
    /// program runs on, now that a worker's reply can wake a park on either
    /// mechanism. The lock `StdinLock` takes is the process's, which is what
    /// makes one reader at a time true here as it is anywhere else.
    Stdin { reply: Sender<io::Result<Vec<u8>>> },
    /// **The next chunk of standard input**
    /// ([ADR-172](../../../../docs/specification/adr/adr-172.md) D4), for a
    /// stream a program walks a line at a time.
    ///
    /// **A chunk and not a line**, which is the whole of why `io::lines` can
    /// pause without becoming slower than the blocking reader it replaces: a
    /// hop to a worker and back costs a wake-up, and a program that reads a
    /// million lines would pay a million of them. The caller finds its line
    /// endings in what comes back and asks again when the buffer runs out, so
    /// the hops are one per buffer.
    ///
    /// **Read into `into` at `at`, the buffer handed back with it** (#4143):
    /// the caller reuses its buffers, so only bytes the buffer never had are
    /// zeroed, and its length is left as it is, past what the read brought;
    /// the answer is the buffer and how many bytes came. Zero is the end of
    /// the stream, which is what a read of zero bytes means everywhere.
    StdinAt {
        into: Vec<u8>,
        at: usize,
        want: usize,
        reply: Sender<io::Result<(Vec<u8>, usize)>>,
    },
    /// **The next chunk of standard input, read into a buffer the caller
    /// hands over and given back with it** (ADR-stream-buffers-v1 D1, D5):
    /// `io::lines()`' pool reuses its buffers, so the read appends to `into`
    /// and the reply carries the buffer and the bytes read, a failure
    /// included. The reply is a bounded channel the caller keeps for the
    /// whole loop, so a step allocates nothing.
    StdinInto {
        into: Vec<u8>,
        want: usize,
        reply: std::sync::mpsc::SyncSender<(Vec<u8>, io::Result<usize>)>,
    },
    /// Stop after everything already queued. What shutdown sends (ADR-297 D6).
    Stop,
}

/// Which way a socket has to be ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interest {
    /// There is something to read, or the peer has gone.
    Readable,
    /// A write will not block.
    Writable,
}

thread_local! {
    /// Whether this thread is one of the runtime's I/O workers.
    static IS_IO_WORKER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the calling thread is an I/O worker.
///
/// The assertion behind ADR-037 D2's line: the I/O thread is the compiler's,
/// so `std`'s user-facing functions are never *on* it.
pub fn on_io_worker() -> bool {
    IS_IO_WORKER.with(std::cell::Cell::get)
}

/// The worker threads, and the queue they share.
pub(super) struct Workers {
    /// `mpsc::Sender` is `Send` but not `Sync`, and the runtime is a
    /// `&'static` every thread reaches - so the handle is behind a lock. At
    /// `user-pool = 1` there is one user thread and it is uncontended
    /// by construction (ADR-037 D2).
    inbox: Mutex<Sender<Op>>,
    /// Operations queued and not yet answered. Shutdown's deadline watches
    /// this, and it is what makes the drain bounded rather than hopeful
    /// (ADR-297 D6).
    pending: Arc<AtomicUsize>,
    /// The threads, started by the first operation queued and not before
    /// (ADR-303 D4 as amended, supervisor, 2026-12-06): a program that never
    /// queues one never starts a thread.
    threads: Mutex<Threads>,
    /// Whether `threads` has been started, read without its lock.
    started: AtomicBool,
}

/// The workers not yet started, or the ones that are.
struct Threads {
    /// The queue's far end until the threads are started, and dropped by the
    /// drain, so a send after shutdown fails as it always did.
    outbox: Option<Arc<Mutex<Receiver<Op>>>>,
    count: usize,
    /// **No handle under `cfg(kani)`** (ADR-proof-kani-v1 D4 amendment 5):
    /// Kani starts no OS thread, and the drop glue of a `JoinHandle` reaches
    /// std's own `catch_unwind`, which kani-compiler 0.68 cannot compile.
    #[cfg(not(kani))]
    running: Vec<std::thread::JoinHandle<()>>,
}

impl Workers {
    /// Ready `count` of them. At least one, always (D4); none runs before the
    /// first operation is queued.
    pub(super) fn start(count: usize) -> Workers {
        let (inbox, outbox) = channel::<Op>();
        Workers {
            inbox: Mutex::new(inbox),
            pending: Arc::new(AtomicUsize::new(0)),
            threads: Mutex::new(Threads {
                outbox: Some(Arc::new(Mutex::new(outbox))),
                count: count.max(1),
                #[cfg(not(kani))]
                running: Vec::new(),
            }),
            started: AtomicBool::new(false),
        }
    }

    /// Start the threads if nobody has. Not under `cfg(kani)`, where
    /// [`install`] installs nothing (ADR-proof-kani-v1 D4 amendment 5).
    #[cfg(not(kani))]
    fn start_threads(&self) {
        if self.started.load(Ordering::Acquire) {
            return;
        }
        let mut held = self.threads.lock().unwrap_or_else(|e| e.into_inner());
        if self.started.load(Ordering::Acquire) {
            return;
        }
        if let Some(outbox) = held.outbox.clone() {
            for n in 0..held.count {
                let outbox = Arc::clone(&outbox);
                let pending = Arc::clone(&self.pending);
                let thread = std::thread::Builder::new()
                    .name(format!("nikaia-io-{n}"))
                    .spawn(move || run(&outbox, &pending))
                    .expect("the runtime's I/O thread starts");
                held.running.push(thread);
            }
        }
        self.started.store(true, Ordering::Release);
    }

    /// Queue one operation. `false` if the workers have already stopped, which
    /// is what a caller after shutdown sees.
    pub(super) fn send(&self, op: Op) -> bool {
        // **No I/O thread was installed** (ADR-threads-v3 D9): nothing else
        // is ever in flight, so the operation runs here, as ADR-263 D1 runs a
        // file operation on an idle runtime; after the drain it is refused,
        // as a queued one is.
        let Some(start) = THREADS.get() else {
            if self.started.load(Ordering::Acquire) {
                return false;
            }
            perform(op);
            return true;
        };
        start(self);
        self.pending.fetch_add(1, Ordering::SeqCst);
        let inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
        if inbox.send(op).is_err() {
            self.pending.fetch_sub(1, Ordering::SeqCst);
            return false;
        }
        true
    }

    /// **Work that waits on something outside this process, on a thread of
    /// its own** ([ADR-243](../../../../docs/specification/adr/adr-243.md) D3).
    ///
    /// A child process runs for as long as it runs, and an I/O worker that
    /// waited on one would hold up every read queued behind it - `io-workers`
    /// is `1` by default, which is the ceiling
    /// [ADR-303](../../../../docs/specification/adr/adr-303.md) took away from
    /// readiness waits. So the wait gets a thread, and everything a worker's
    /// reply does after the operation this does too: the reply goes in its
    /// channel, **both bells** ring, and the operation counts in `pending` from
    /// before the thread starts until after the bell, so a caller never sees an
    /// answered operation as one nobody is working on.
    #[cfg(not(kani))]
    pub(super) fn beside<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Option<Receiver<T>> {
        let _ = WAITING.set(Workers::drain_threads);
        let (reply, answer) = channel();
        self.pending.fetch_add(1, Ordering::SeqCst);
        let pending = Arc::clone(&self.pending);
        let started = std::thread::Builder::new()
            .name("nikaia-child".to_string())
            .spawn(move || {
                let _ = reply.send(work());
                super::ring_the_bell();
                pending.fetch_sub(1, Ordering::SeqCst);
            });
        match started {
            Ok(_) => Some(answer),
            Err(_) => {
                self.pending.fetch_sub(1, Ordering::SeqCst);
                None
            }
        }
    }

    /// **[`Workers::beside`] on the harness's thread under `cfg(kani)`**
    /// (ADR-proof-kani-v1 D4 amendment 5): no OS thread starts, so the work
    /// runs here and its reply is in the channel before the caller reads it.
    #[cfg(kani)]
    pub(super) fn beside<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> Option<Receiver<T>> {
        let (reply, answer) = channel();
        let _ = reply.send(work());
        super::ring_the_bell();
        Some(answer)
    }

    pub(super) fn pending(&self) -> usize {
        self.pending.load(Ordering::SeqCst)
    }

    /// Drain, bounded by `deadline`, then stop (ADR-297 D6).
    ///
    /// Returns how many operations had not finished when the deadline expired,
    /// which is what the warning names. This cannot hang: the timer is the
    /// caller's own clock and does not depend on any operation making
    /// progress.
    pub(super) fn drain(&self, deadline: std::time::Duration) -> usize {
        // **Nothing ever left this thread** (ADR-threads-v3 D9): with no I/O
        // thread installed and no child waited on [`Workers::beside`], every
        // operation ran on the calling thread and is answered, so there is
        // nothing to wait for and no thread to join. The queue is closed all
        // the same: a send after the drain is refused, as a queued one is.
        let Some(waiting) = WAITING.get() else {
            self.started.store(true, Ordering::Release);
            return self.pending();
        };
        waiting(self, deadline)
    }

    /// [`Workers::drain`] where something may have left this thread: wait for
    /// it within `deadline`, then stop the threads.
    #[cfg(not(kani))]
    fn drain_threads(&self, deadline: std::time::Duration) -> usize {
        let until = std::time::Instant::now() + deadline;
        while self.pending() > 0 && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let left = self.pending();

        let threads = {
            let mut held = self.threads.lock().unwrap_or_else(|e| e.into_inner());
            held.outbox = None;
            self.started.store(true, Ordering::Release);
            std::mem::take(&mut held.running)
        };
        {
            let inbox = self.inbox.lock().unwrap_or_else(|e| e.into_inner());
            for _ in 0..threads.len() {
                self.pending.fetch_add(1, Ordering::SeqCst);
                let _ = inbox.send(Op::Stop);
            }
        }
        if left == 0 {
            for thread in threads {
                let _ = thread.join();
            }
        }
        // With work still outstanding the threads are left to the process's
        // exit rather than joined: joining them is exactly the wait the
        // deadline has already expired on.
        left
    }
}

/// **How the I/O threads start, where the program installed them**
/// (ADR-threads-v3 D9): set by [`install`], which the generated `main` calls
/// only where the program can have something else in flight. Reached through
/// this pointer alone, so a program that never installs it links no thread
/// start.
static THREADS: std::sync::OnceLock<fn(&Workers)> = std::sync::OnceLock::new();

/// **How the drain waits, where something can leave this thread**: set by
/// [`install`] and by the first [`Workers::beside`], so a program that does
/// neither links no wait, no sleep and no thread join (ADR-threads-v3 D9).
static WAITING: std::sync::OnceLock<fn(&Workers, std::time::Duration) -> usize> =
    std::sync::OnceLock::new();

/// Install the I/O threads (ADR-threads-v3 D9).
#[cfg(not(kani))]
pub(super) fn install() {
    let _ = THREADS.set(Workers::start_threads);
    let _ = WAITING.set(Workers::drain_threads);
}

/// **No I/O thread under `cfg(kani)`** (ADR-proof-kani-v1 D4 amendment 5,
/// the platform layer's `cfg(kani)` arm): every operation runs on the
/// harness's thread, the path of a program that installs none (D9).
#[cfg(kani)]
pub(super) fn install() {}

/// One worker's whole life.
fn run(outbox: &Mutex<Receiver<Op>>, pending: &AtomicUsize) {
    IS_IO_WORKER.with(|flag| flag.set(true));
    loop {
        let op = {
            let held = match outbox.lock() {
                Ok(held) => held,
                Err(poisoned) => poisoned.into_inner(),
            };
            held.recv()
        };
        let Ok(op) = op else { return };
        if matches!(op, Op::Stop) {
            pending.fetch_sub(1, Ordering::SeqCst);
            return;
        }
        perform(op);
        // **The bell first and the count second**, which is the opposite of
        // what this did and the ordering the caller needs.
        //
        // The reply is in its channel by now; the bell says *an answer landed*
        // and `pending` says *something is still outstanding*. A caller that
        // finds neither concludes **nothing can move** — `exec::block_on`
        // panics about a waker nobody arranged, or spins out its
        // `cleanup-deadline` and abandons the task. Dropping the count first
        // opened exactly that window: for the few instructions between the two
        // writes, an operation that had already answered was invisible in both.
        //
        // The other order's argument was that a woken caller should see the
        // finished count rather than the one before it. It costs nothing to be
        // wrong that way round: the caller re-polls, finds the reply, and a
        // `pending` that is briefly one too high only ever makes it **wait**
        // instead of declaring the runtime stuck. Measured before this:
        // `a_future_fed_from_a_worker_finishes_under_block_on` went red about
        // two runs in five of its binary.
        super::ring_the_bell();
        pending.fetch_sub(1, Ordering::SeqCst);
    }
}

/// What a worker actually does. Every arm is `std`'s own code, which is the
/// whole point of `Op` being closed.
fn perform(op: Op) {
    match op {
        Op::Read { named, reply } => {
            let _ = reply.send(read_whole(&named));
        }
        #[cfg(target_os = "linux")]
        Op::ReadOpened { file, reply } => {
            let _ = reply.send(read_opened(file));
        }
        Op::Stdin { reply } => {
            use std::io::Read;

            let mut bytes = Vec::new();
            let read = std::io::stdin()
                .lock()
                .read_to_end(&mut bytes)
                .map(|_| bytes);
            let _ = reply.send(read);
        }
        Op::StdinAt {
            mut into,
            at,
            want,
            reply,
        } => {
            use std::io::Read;

            // **One read and not a loop to fill the buffer.** Short is not the
            // end of a stream, and a caller that asked for a chunk wants
            // whatever is there now - a pipe that produces a line a second is
            // a program that prints a line a second, and filling 64 KiB first
            // would make it a program that prints nothing for eighteen hours.
            // The buffer keeps its length, so a reused one is never zeroed
            // again: only the bytes it grows by are (#4143).
            if into.len() < at + want {
                into.resize(at + want, 0);
            }
            let read = std::io::stdin()
                .lock()
                .read(&mut into[at..at + want])
                .map(|n| (into, n));
            let _ = reply.send(read);
        }
        Op::StdinInto {
            mut into,
            want,
            reply,
        } => {
            use std::io::Read;

            // One read, as `StdinAt`'s, after what the buffer already holds.
            let from = into.len();
            into.resize(from + want, 0);
            let read = std::io::stdin().lock().read(&mut into[from..]);
            into.truncate(from + *read.as_ref().unwrap_or(&0));
            let _ = reply.send((into, read));
        }
        Op::Stop => {}
    }
}

/// The blocking write: D3's fallback for a file that leaves the program.
///
/// It runs on the **calling** thread, and there is no `Op` for it. A caller
/// that is going to wait for its own write gains nothing from handing it to
/// another thread: it pays a wake-up and buys no overlap. What would earn the
/// worker is a *batch* of writes, the way [`Op::Read`] earns it for a batch of
/// reads - and no lowering asks for one, so the variant that would carry it is
/// not written until something needs it.
pub(super) fn blocking_write(
    named: crate::fs::Named<'_>,
    bytes: &[u8],
    append: bool,
    create: bool,
) -> io::Result<()> {
    use std::io::Write;

    named
        .open(crate::fs::Opening::writing(append, create))?
        .write_all(bytes)
}

/// **A FIFO (or a device) read to its end on the descriptor the caller
/// opened `O_NONBLOCK`** (#3398), with the semantics of the blocking `open`
/// it replaces: the wait for a writer is a `poll` here instead of in `open`.
///
/// Linux reports no `POLLHUP` on such a descriptor until a writer has opened
/// the FIFO (`fifo_open` keeps the writer count the reader saw), so `poll`
/// waits while none has come, and answers once one has - with its bytes still
/// in the pipe, even where it has written and closed already. From there the
/// read is the blocking one: the flag is cleared and the descriptor read to
/// its end, which is where the last writer closes.
#[cfg(target_os = "linux")]
fn read_opened(file: std::fs::File) -> io::Result<Vec<u8>> {
    use rustix::event::{PollFd, PollFlags, poll};
    use rustix::fs::{OFlags, fcntl_getfl, fcntl_setfl};
    use std::io::Read;

    loop {
        let mut wait = [PollFd::new(&file, PollFlags::IN)];
        match poll(&mut wait, None) {
            Ok(_) if !wait[0].revents().is_empty() => break,
            Ok(_) | Err(rustix::io::Errno::INTR) => {}
            Err(e) => return Err(e.into()),
        }
    }
    fcntl_setfl(&file, fcntl_getfl(&file)? - OFlags::NONBLOCK)?;
    let mut bytes = Vec::new();
    (&file).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// A whole file, read as `std::fs::read` reads it: opened, sized, and read
/// into a buffer of that size, the open waiting where a FIFO waits for its
/// writer.
fn read_whole(named: &crate::fs::NamedBuf) -> io::Result<Vec<u8>> {
    use std::io::Read;

    let mut file = named.as_named().open(crate::fs::Opening::READ)?;
    let size = file.metadata().map(|m| m.len() as usize).unwrap_or(0);
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(size).map_err(io::Error::other)?;
    file.read_to_end(&mut bytes)?;
    Ok(bytes)
}
