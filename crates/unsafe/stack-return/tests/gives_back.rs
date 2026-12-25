//! What `give_back` does on a real stack. Not under Miri, which has no
//! `madvise` and no `/proc` (README).
#![cfg(all(target_os = "linux", target_pointer_width = "64", not(miri)))]

use std::hint::black_box;
use std::sync::Mutex;

const MIB: usize = 1 << 20;

/// The memory is the process's, so the tests that read it take turns.
static ALONE: Mutex<()> = Mutex::new(());

/// The process's memory in use, in KiB.
fn resident() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("VmRSS")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

/// `levels` frames deep; `at_the_end` runs in the last. The sum reads every
/// frame's values again on the way back.
#[inline(never)]
fn deep(levels: u64, at_the_end: &dyn Fn()) -> u64 {
    let here = black_box([levels; 8]);
    if levels == 0 {
        at_the_end();
        return 0;
    }
    let below = deep(levels - 1, at_the_end);
    assert_eq!(black_box(&here), &[levels; 8]);
    below + here[3]
}

fn on_a_stack<T: Send + 'static>(bytes: usize, body: impl FnOnce() -> T + Send + 'static) -> T {
    let thread = std::thread::Builder::new().stack_size(bytes).spawn(body);
    thread.unwrap().join().unwrap()
}

#[test]
fn a_deep_call_that_ended_gives_its_memory_back() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    on_a_stack(1024 * MIB, || {
        let before = resident();
        for _ in 0..3 {
            let sum = deep(1_000_000, &|| {});
            assert_eq!(sum, 1_000_000 * 1_000_001 / 2);
            assert!(resident() > before + 90_000, "the call was not deep");
            assert!(stack_return::give_back(MIB, 64 * 1024));
            assert!(resident() < before + 10_000, "it stayed");
            // Nothing is left to give.
            assert!(!stack_return::give_back(MIB, 64 * 1024));
        }
    });
}

#[test]
fn every_live_frame_keeps_its_values() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    on_a_stack(256 * MIB, || {
        let sum = deep(100_000, &|| {
            // Asked for less than the least, it keeps the least.
            deep(100_000, &|| {});
            assert!(stack_return::give_back(0, 0));
        });
        assert_eq!(sum, 100_000 * 100_001 / 2);
    });
}

#[test]
fn a_shallow_stack_is_left_alone() {
    on_a_stack(1024 * MIB, || {
        deep(100, &|| {});
        assert!(!stack_return::give_back(MIB, 64 * 1024));
    });
    // Smaller than what is asked about.
    on_a_stack(256 * 1024, || {
        assert!(!stack_return::give_back(MIB, 64 * 1024));
    });
}

/// The test harness runs each test on a thread, so the first thread is asked
/// in a process of its own: a fork has the forking thread as its first. That
/// one stands on a thread's stack, which is not the first thread's to give.
#[test]
fn a_first_thread_on_another_stack_gives_nothing() {
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    on_a_stack(64 * MIB, || {
        // SAFETY: the child has one thread, whose copy of the heap no other
        // was changing (`ALONE`), and ends with `_exit`.
        unsafe {
            let child = libc::fork();
            if child == 0 {
                deep(20_000, &|| {});
                libc::_exit(i32::from(stack_return::give_back(MIB, 64 * 1024)));
            }
            let mut status = 0;
            assert_eq!(libc::waitpid(child, &raw mut status, 0), child);
            assert_eq!(status, 0);
        }
    });
}

/// On a signal's own stack the local is outside the thread's, and the frames
/// the signal broke into are live below it or not: nothing is given back.
#[test]
fn a_signals_stack_is_left_alone() {
    use std::sync::atomic::{AtomicI32, Ordering};
    static SAID: AtomicI32 = AtomicI32::new(-1);
    extern "C" fn on_signal(_: libc::c_int) {
        let gave = stack_return::give_back(MIB, 64 * 1024);
        SAID.store(i32::from(gave), Ordering::SeqCst);
    }
    let _alone = ALONE.lock().unwrap_or_else(|e| e.into_inner());
    on_a_stack(256 * MIB, || {
        // Measured before the handler asks, which must allocate nothing.
        stack_return::give_back(MIB, 64 * 1024);
        deep(100_000, &|| {});
        let mut other = vec![0u8; 8 * MIB];
        // SAFETY: the stack outlives the signal, the handler has the type
        // `sigaction` asks for, and `raise` returns once it has run.
        unsafe {
            let mut stack: libc::stack_t = core::mem::zeroed();
            stack.ss_sp = other.as_mut_ptr().cast();
            stack.ss_size = other.len();
            assert_eq!(libc::sigaltstack(&raw const stack, std::ptr::null_mut()), 0);
            let mut action: libc::sigaction = core::mem::zeroed();
            action.sa_sigaction = on_signal as extern "C" fn(libc::c_int) as usize;
            action.sa_flags = libc::SA_ONSTACK;
            assert_eq!(
                libc::sigaction(libc::SIGUSR1, &raw const action, std::ptr::null_mut()),
                0
            );
            libc::raise(libc::SIGUSR1);
            stack.ss_flags = libc::SS_DISABLE;
            libc::sigaltstack(&raw const stack, std::ptr::null_mut());
        }
        assert_eq!(SAID.load(Ordering::SeqCst), 0);
        assert!(stack_return::give_back(MIB, 64 * 1024));
    });
}
