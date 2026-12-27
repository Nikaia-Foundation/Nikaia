//! What a raised limit leaves as it was. The first thread and its limit are
//! the process's, so each test runs this binary again without a harness.

#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64"),
    not(miri)
)))]
fn main() {
    stack_limit::say_overflow(0);
}

#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64"),
    not(miri)
))]
fn main() {
    linux::main();
}

#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64"),
    not(miri)
))]
mod linux {
    use std::hint::black_box;
    use std::os::unix::process::ExitStatusExt;
    use std::process::{Command, Output};

    const MIB: u64 = 1 << 20;

    fn limit() -> libc::rlimit {
        let mut limit = libc::rlimit {
            rlim_cur: 0,
            rlim_max: 0,
        };
        // SAFETY: the call fills in a local.
        assert_eq!(
            unsafe { libc::getrlimit(libc::RLIMIT_STACK, &raw mut limit) },
            0
        );
        limit
    }

    #[inline(never)]
    fn deep(levels: u64) -> u64 {
        let here = black_box([levels; 16]);
        if levels == 0 {
            0
        } else {
            deep(levels - 1).wrapping_add(here[3])
        }
    }

    fn again(what: &str) -> Output {
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.arg(what);
        stack_limit::child_has(&mut command, 8 * MIB);
        command.output().unwrap()
    }

    /// What a program with a recursion does at its start.
    fn raised(bytes: u64) {
        let mut to = limit();
        to.rlim_cur = bytes;
        // SAFETY: the call reads a local.
        assert_eq!(
            unsafe { libc::setrlimit(libc::RLIMIT_STACK, &raw const to) },
            0
        );
        stack_limit::say_overflow(bytes as usize);
    }

    pub fn main() {
        match std::env::args().nth(1).as_deref() {
            Some("deep") => {
                raised(256 * MIB);
                // 30 MiB at least, far past the 8 MiB of the start.
                black_box(deep(300_000));
            }
            Some("too-deep") => {
                raised(64 * MIB);
                black_box(deep(100_000_000));
            }
            Some("elsewhere") => {
                raised(64 * MIB);
                // SAFETY: none; the fault is what is asked about.
                unsafe { black_box(16 as *const u8).read_volatile() };
            }
            Some("thread") => {
                raised(64 * MIB);
                let _ = std::thread::spawn(|| black_box(deep(100_000_000))).join();
            }
            Some("limit") => print!("{}", limit().rlim_cur),
            _ => tests(),
        }
    }

    fn tests() {
        assert!(again("deep").status.success());

        let over = again("too-deep");
        assert_eq!(over.status.signal(), Some(libc::SIGABRT));
        let said = String::from_utf8_lossy(&over.stderr);
        assert!(
            said.contains("thread 'main' has overflowed its stack"),
            "{said}"
        );

        // Any other fault ends as it did, and a thread's overflow is Rust's to say.
        let other = again("elsewhere");
        assert_eq!(other.status.signal(), Some(libc::SIGSEGV));
        assert!(!String::from_utf8_lossy(&other.stderr).contains("overflowed"));
        let thread = again("thread");
        assert_eq!(thread.status.signal(), Some(libc::SIGABRT));
        let said = String::from_utf8_lossy(&thread.stderr);
        assert!(
            said.contains("overflowed its stack") && !said.contains("'main'"),
            "{said}"
        );

        // A child has the limit it is given, and the one who starts it keeps its own.
        raised(64 * MIB);
        assert_eq!(again("limit").stdout, (8 * MIB).to_string().into_bytes());
        assert_eq!(limit().rlim_cur, 64 * MIB);
        println!("a raised limit: ok");
    }
}
