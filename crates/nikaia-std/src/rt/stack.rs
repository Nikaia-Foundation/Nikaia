//! **The stack of a program that has a recursion**
//! ([ADR-recursion-depth-v1](../../../../docs/specification/adr/adr-recursion-depth-v1.md)
//! D6): its `main` and the threads that run its functions may go as deep as
//! half of the memory that is free, and what a deep call took goes back to the
//! system where the thread waits.
//!
//! **Only what the generated `main` installed** (ADR-threads-v3 D9): it calls
//! [`raise`] where the compiler found a recursion that stays a call, or a type
//! that holds itself, within its reach, and [`install_threads`] where it also
//! reaches tasks. Every other program starts as before and links none of this.
//!
//! What stays here are the platform calls (ADR-platform-layer-v1). The sizes
//! and the depths are Nikaia's, `runtime/deep_stack.nika`.

use std::io::Result;
use std::sync::OnceLock;

use crate::block::Text;

#[cfg(all(target_os = "linux", target_pointer_width = "64", not(kani)))]
use crate::runtime::deep_stack::stack_limit;
use crate::runtime::deep_stack::{free_memory, stack_given};
#[cfg(target_os = "linux")]
use crate::runtime::deep_stack::{stack_kept, stack_reached};

/// **What a program with a recursion installed**: function values, so that a
/// program without one links nothing of them.
static REST: OnceLock<fn()> = OnceLock::new();

/// The same for the threads that run its functions beside `main`.
static THREADS: OnceLock<Threads> = OnceLock::new();

struct Threads {
    rest_of: fn(&rayon::ThreadPool),
    size: fn() -> Option<usize>,
}

/// The stack a thread has without this: `std::thread`'s.
const THREAD: i64 = 2 << 20;

/// **The threads this program starts from here on get the large stack**: the
/// generated `main` of a program with a recursion that starts any calls it. A
/// library with a recursion calls it at each entry; a call itself runs on its
/// host's thread.
pub fn install_threads() {
    let _ = REST.set(give_back);
    THREADS.get_or_init(|| Threads {
        rest_of: |pool| pool.spawn_broadcast(|_| give_back()),
        size: || {
            // Asked of the system once.
            static SIZE: OnceLock<Option<usize>> = OnceLock::new();
            let found = || stack_given(free_memory(&mut read), THREAD, &mut threads, &mut given);
            *SIZE.get_or_init(|| found().map(bytes))
        },
    });
}

fn give_back() {
    #[cfg(target_os = "linux")]
    stack_return::give_back(bytes(stack_reached()), bytes(stack_kept()));
}

/// **The generated `main` of a program with a recursion begins here**: its
/// stack may grow as far as half of the memory that is free now. The kernel
/// holds the first thread's stack against the limit of the moment, so raising
/// the soft one needs no thread of its own. Where the limit cannot be raised,
/// or is as high already, the program runs with what it has. Done once: a loop
/// that starts again as a recursion comes here each time.
pub fn raise() {
    static RAISED: std::sync::Once = std::sync::Once::new();
    RAISED.call_once(raise_now);
}

fn raise_now() {
    let _ = REST.set(give_back);
    #[cfg(all(target_os = "linux", target_pointer_width = "64", not(kani)))]
    {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        let limit = getrlimit(Resource::Stack);
        let of = |limit: Option<u64>| limit.map_or(i64::MAX, |most| most.min(MOST) as i64);
        let Some(size) = stack_limit(free_memory(&mut read), of(limit.current), of(limit.maximum))
        else {
            return;
        };
        let raised = Rlimit {
            current: Some(size as u64),
            maximum: limit.maximum,
        };
        if setrlimit(Resource::Stack, raised).is_ok() {
            let _ = BEFORE.set(limit.current.unwrap_or(MOST));
            ::stack_limit::say_overflow(bytes(size));
        }
    }
}

/// The largest limit `runtime/deep_stack.nika` is told of.
#[cfg(all(target_os = "linux", target_pointer_width = "64", not(kani)))]
const MOST: u64 = i64::MAX as u64;

/// The soft limit [`raise`] found, where it raised it.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
static BEFORE: OnceLock<u64> = OnceLock::new();

/// **A child starts with the limit this program was started with**: it would
/// inherit the raised one, and a C library gives threads stacks of that size.
/// Nothing where no limit was raised.
#[inline]
pub(crate) fn for_child(command: &mut std::process::Command) {
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    if let Some(before) = BEFORE.get() {
        ::stack_limit::child_has(command, *before);
    }
    #[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
    let _ = command;
}

/// **This thread is about to wait**: what a deep call took of its stack goes
/// back, where the program has a recursion and one went deep.
#[inline]
pub(crate) fn rest() {
    if let Some(give_back) = REST.get() {
        give_back();
    }
}

/// **A walk on `pool` is over**: rayon says nothing when a thread of it goes to
/// sleep, so each gives back what a deep call in the walk took.
pub(crate) fn rest_of(pool: &rayon::ThreadPool) {
    if let Some(threads) = THREADS.get() {
        (threads.rest_of)(pool);
    }
}

/// **Start a detached thread that runs the program's functions**, with the
/// large stack where the program installed it and the system gives one.
/// `body` makes what the thread runs, once more where the first was refused.
pub(crate) fn spawn<F: FnOnce() + Send + 'static>(name: &str, body: impl Fn() -> F) -> Result<()> {
    let builder = || std::thread::Builder::new().name(name.into());
    if let Some(bytes) = for_threads()
        && builder().stack_size(bytes).spawn(body()).is_ok()
    {
        return Ok(());
    }
    builder().spawn(body()).map(drop)
}

/// The stack of a thread that runs the program's functions, in bytes: `None`
/// where it is the one such a thread always has.
#[inline]
pub(crate) fn for_threads() -> Option<usize> {
    THREADS.get().and_then(|threads| (threads.size)())
}

/// Whether the system gives a stack of `size` bytes: one is asked for and
/// handed back.
fn given(size: i64) -> bool {
    std::thread::Builder::new()
        .stack_size(bytes(size))
        .spawn(|| ())
        .is_ok_and(|thread| thread.join().is_ok())
}

/// How many threads may ask for a stack at once.
fn threads() -> i64 {
    std::thread::available_parallelism().map_or(1, |n| n.get() as i64)
}

fn bytes(size: i64) -> usize {
    usize::try_from(size).unwrap_or(0)
}

/// **A file of the system** (ADR-platform-layer-v1), on 64 bits; empty where
/// there is none, and where the large stack was not tried (D6): the program
/// then runs as it does without a recursion.
fn read(path: &str) -> Text {
    if cfg!(all(target_os = "linux", target_pointer_width = "64")) {
        std::fs::read_to_string(path).unwrap_or_default().into()
    } else {
        Text::new()
    }
}
