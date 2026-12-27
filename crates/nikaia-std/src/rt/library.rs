//! **The threads a library's `_async` calls run on**
//! ([ADR-284](../../../../docs/specification/adr/adr-284.md) D9): kept and
//! handed the next call rather than started and ended for each one.
//!
//! A thread that has finished a call waits for the next; one that has waited
//! [`IDLE`] for nothing ends. No call waits for a thread: where none is idle, a
//! new one starts - a call may pause for as long as its work does, and a pool
//! of fixed size would make the next call wait for it.

use crate::rt::sync::Mutex;
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

/// One call, as the library hands it over.
pub type Job = Box<dyn FnOnce() + Send>;

/// How long a thread with nothing to do waits for something before it ends.
pub const IDLE: Duration = Duration::from_secs(60);

/// The threads waiting for a call, each by a number of its own.
type Waiting = Mutex<Vec<(u64, Sender<Job>)>>;

fn idle() -> &'static Waiting {
    static IDLE_THREADS: OnceLock<Waiting> = OnceLock::new();
    IDLE_THREADS.get_or_init(|| Mutex::new(Vec::new()))
}

/// **Run `job` on a library thread**: an idle one, or a new one.
pub fn run(job: Job) {
    let mut job = job;
    loop {
        let taken = idle().lock().unwrap_or_else(|held| held.into_inner()).pop();
        let Some((_, waiting)) = taken else {
            break;
        };
        match waiting.send(job) {
            Ok(()) => return,
            // It ended between being listed and being asked: the next one.
            Err(returned) => job = returned.0,
        }
    }
    start(job);
}

fn start(first: Job) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let (handed, waits): (Sender<Job>, Receiver<Job>) = channel();
    let work = move || {
        first();
        // About to wait for the next call (ADR-output-buffering-v1 D3.1).
        crate::io::out_point();
        loop {
            idle()
                .lock()
                .unwrap_or_else(|held| held.into_inner())
                .push((number, handed.clone()));
            crate::rt::stack::rest();
            match waits.recv_timeout(IDLE) {
                Ok(job) => {
                    job();
                    crate::io::out_point();
                }
                Err(RecvTimeoutError::Timeout) => {
                    let mut list = idle().lock().unwrap_or_else(|held| held.into_inner());
                    match list.iter().position(|(listed, _)| *listed == number) {
                        // Nobody took it: it ends, listed nowhere.
                        Some(at) => {
                            list.remove(at);
                            return;
                        }
                        // Taken while it gave up: a call is on its way.
                        None => {
                            drop(list);
                            if let Ok(job) = waits.recv() {
                                job();
                                crate::io::out_point();
                            }
                        }
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    };
    // A refused thread drops what it was to run, so the work waits outside.
    let work = std::sync::Arc::new(Mutex::new(Some(work)));
    crate::rt::stack::spawn("nikaia-library", || {
        let work = work.clone();
        move || {
            let work = work.lock().unwrap_or_else(|held| held.into_inner()).take();
            if let Some(work) = work {
                work();
            }
        }
    })
    .expect("a library thread starts");
}
