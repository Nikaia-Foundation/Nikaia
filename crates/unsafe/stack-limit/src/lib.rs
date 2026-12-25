//! **What a raised limit of the first thread's stack needs beside it**
//! (ADR-recursion-depth-v1 D6, ADR-218). A program with a recursion raises its
//! soft `RLIMIT_STACK` when it starts; that call is safe and not here. Rust's
//! own message for an overflow then no longer knows where the stack ends
//! ([`say_overflow`]), and a child would inherit the limit ([`child_has`]).
//!
//! The README holds the argument for each `unsafe`.

/// **The first thread's overflow is said and ends the program as Rust's own
/// does**: the message on standard error, and an abort. Called on the first
/// thread, near the top of its stack, which may be `bytes` long. Every other
/// fault goes to the handler that was there.
///
/// Linux on x86-64 and AArch64; elsewhere nothing happens.
pub fn say_overflow(bytes: usize) {
    system::say_overflow(bytes);
}

/// **`command`'s child starts with the soft limit `soft`** for its stack, and
/// so do the threads and programs it starts.
#[cfg(unix)]
pub fn child_has(command: &mut std::process::Command, soft: u64) {
    system::child_has(command, soft);
}

#[cfg(all(target_os = "linux", target_pointer_width = "64", not(miri)))]
mod system {
    use std::os::unix::process::CommandExt;

    pub fn child_has(command: &mut std::process::Command, soft: u64) {
        let lowered = move || {
            let mut limit = libc::rlimit {
                rlim_cur: 0,
                rlim_max: 0,
            };
            // SAFETY: both calls read or fill a local of the type they ask
            // for, and both are plain system calls, which a child between
            // `fork` and `exec` may make.
            unsafe {
                if libc::getrlimit(libc::RLIMIT_STACK, &raw mut limit) == 0 {
                    limit.rlim_cur = soft.min(limit.rlim_max);
                    libc::setrlimit(libc::RLIMIT_STACK, &raw const limit);
                }
            }
            Ok(())
        };
        // SAFETY: `lowered` allocates nothing, takes no lock and touches only
        // its own locals (README).
        unsafe { command.pre_exec(lowered) };
    }

    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    pub fn say_overflow(_bytes: usize) {}

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    pub use fault::say_overflow;

    #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
    mod fault {
        use std::ffi::{c_int, c_void};
        use std::sync::OnceLock;

        /// What the handler asks, written once before it is installed.
        struct First {
            /// The first thread, and its stack as far as it may reach.
            thread: i64,
            low: usize,
            high: usize,
            /// What handled each signal before.
            segv: libc::sigaction,
            bus: libc::sigaction,
        }

        static FIRST: OnceLock<First> = OnceLock::new();

        /// How far above the stack pointer an overflow's address may lie: a
        /// frame made at once whose first access is in its middle.
        const FRAME: usize = 1 << 20;

        pub fn say_overflow(bytes: usize) {
            let frame = 0u8;
            let here = std::hint::black_box(&raw const frame) as usize;
            // `syscall`, as `gettid` would be linked into programs that never
            // come here, and Rust's std then takes it too.
            // SAFETY: both take nothing and answer a number.
            let (process, thread) = unsafe { (libc::getpid(), libc::syscall(libc::SYS_gettid)) };
            if i64::from(process) != thread || FIRST.get().is_some() {
                return;
            }
            let (Some(segv), Some(bus)) = (before(libc::SIGSEGV), before(libc::SIGBUS)) else {
                return;
            };
            let first = First {
                thread,
                low: here.saturating_sub(bytes),
                // This call's callers lie above it, a few frames.
                high: here.saturating_add(FRAME),
                segv,
                bus,
            };
            if FIRST.set(first).is_err() {
                return;
            }
            // SAFETY: all-zero is a `sigaction` with an empty mask.
            let mut action: libc::sigaction = unsafe { core::mem::zeroed() };
            action.sa_sigaction = on_fault as extern "C" fn(_, _, _) as usize;
            action.sa_flags = libc::SA_SIGINFO | libc::SA_ONSTACK;
            for signal in [libc::SIGSEGV, libc::SIGBUS] {
                // SAFETY: `action` is a whole `sigaction` whose handler has
                // the type `SA_SIGINFO` asks for and lives as long as the
                // program; what it reads is written above.
                unsafe { libc::sigaction(signal, &raw const action, core::ptr::null_mut()) };
            }
        }

        fn before(signal: c_int) -> Option<libc::sigaction> {
            // SAFETY: all-zero is a `sigaction`, and the call fills it in.
            unsafe {
                let mut action: libc::sigaction = core::mem::zeroed();
                let asked = libc::sigaction(signal, core::ptr::null(), &raw mut action);
                (asked == 0).then_some(action)
            }
        }

        extern "C" fn on_fault(signal: c_int, info: *mut libc::siginfo_t, context: *mut c_void) {
            let Some(first) = FIRST.get() else {
                return;
            };
            // SAFETY: the kernel hands a handler with `SA_SIGINFO` both
            // pointers, alive for the call; `si_addr` is what a fault carries.
            let (at, stack) = unsafe { ((*info).si_addr() as usize, pointer(context)) };
            // SAFETY: takes nothing and answers a number.
            let own = unsafe { libc::syscall(libc::SYS_gettid) } == first.thread;
            let on_stack = stack >= first.low.saturating_sub(FRAME) && stack < first.high;
            if own && on_stack && at.saturating_add(4096) >= stack && at < stack + FRAME {
                let said = b"\nthread 'main' has overflowed its stack\n\
                    fatal runtime error: stack overflow, aborting\n";
                // SAFETY: `write` reads a static text of that length; `abort`
                // does not return. Both may be called in a handler.
                unsafe {
                    libc::write(2, said.as_ptr().cast(), said.len());
                    libc::abort();
                }
            }
            let before = match signal {
                libc::SIGBUS => &first.bus,
                _ => &first.segv,
            };
            if before.sa_sigaction == libc::SIG_DFL || before.sa_sigaction == libc::SIG_IGN {
                // Back to it, and the instruction faults again.
                // SAFETY: `before` is what `sigaction` answered.
                unsafe { libc::sigaction(signal, before, core::ptr::null_mut()) };
            } else if before.sa_flags & libc::SA_SIGINFO != 0 {
                // SAFETY: a handler installed with `SA_SIGINFO` has this type.
                let handler: extern "C" fn(c_int, *mut libc::siginfo_t, *mut c_void) =
                    unsafe { core::mem::transmute(before.sa_sigaction) };
                handler(signal, info, context);
            } else {
                // SAFETY: a handler installed without it has this one.
                let handler: extern "C" fn(c_int) =
                    unsafe { core::mem::transmute(before.sa_sigaction) };
                handler(signal);
            }
        }

        /// The stack pointer where the fault was.
        ///
        /// # Safety
        /// `context` is what the kernel handed a handler with `SA_SIGINFO`.
        unsafe fn pointer(context: *mut c_void) -> usize {
            let context = context.cast::<libc::ucontext_t>();
            // SAFETY: the caller's promise.
            unsafe {
                #[cfg(target_arch = "x86_64")]
                return (*context).uc_mcontext.gregs[libc::REG_RSP as usize] as usize;
                #[cfg(target_arch = "aarch64")]
                return (*context).uc_mcontext.sp as usize;
            }
        }
    }
}

#[cfg(not(all(target_os = "linux", target_pointer_width = "64", not(miri))))]
mod system {
    #[cfg(unix)]
    pub fn child_has(_command: &mut std::process::Command, _soft: u64) {}

    pub fn say_overflow(_bytes: usize) {}
}
