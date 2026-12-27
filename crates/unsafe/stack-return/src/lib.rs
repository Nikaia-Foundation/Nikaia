//! **The memory a deep call took, given back** (ADR-recursion-depth-v1 D6,
//! ADR-218): the pages of the calling thread's own stack below its current
//! frame go back to the system. The stack keeps its addresses, so a later deep
//! call finds fresh pages there.
//!
//! One safe function, [`give_back`]. The README holds the argument for each
//! `unsafe`.

/// What always stays below the current frame, whatever the caller asks: the
/// frames of the calls made here, and the red zone.
const LEAST: usize = 16 * 1024;

/// **Give the calling thread's unused stack back**, but for the `keep` bytes
/// below the current frame (at least 16 KiB), where the page `reached` bytes
/// below it is in memory: where it is not, no call of late went that deep, and
/// one system call says so. Whether it was given back.
///
/// Linux on 64 bits; elsewhere nothing happens. Nothing either on a stack that
/// is not the thread's own (a signal's, a coroutine's).
pub fn give_back(reached: usize, keep: usize) -> bool {
    system::give_back(reached.max(keep).max(LEAST), keep.max(LEAST))
}

#[cfg(all(target_os = "linux", target_pointer_width = "64", not(miri)))]
mod system {
    use std::cell::Cell;
    use std::ffi::c_void;

    /// Whole blocks are whole pages of every size Linux has on these machines.
    const BLOCK: usize = 64 * 1024;

    thread_local! {
        /// The calling thread's stack, its lowest address and the one past its
        /// highest: `(1, 0)` before the first call, `(0, 0)` where there is none
        /// to give back from, [`FIRST`] on the first thread, whose stack grows
        /// and is looked up each time there is something to give.
        static OWN: Cell<(usize, usize)> = const { Cell::new((1, 0)) };
    }

    /// The bounds of the first thread's stack before it is looked up: any.
    const FIRST: (usize, usize) = (BLOCK, usize::MAX);

    #[inline(never)]
    pub fn give_back(reached: usize, keep: usize) -> bool {
        let frame = 0u8;
        let here = std::hint::black_box(&raw const frame) as usize;
        let own = OWN.with(|own| {
            if own.get() == (1, 0) {
                own.set(measured().unwrap_or((0, 0)));
            }
            own.get()
        });
        let (mut low, high) = own;
        if here <= low || here >= high {
            return false;
        }
        let page = here.saturating_sub(reached) & !(BLOCK - 1);
        if page < low.next_multiple_of(BLOCK) {
            return false;
        }
        let mut held = 0u8;
        // SAFETY: `mincore` reads no memory of the range, it writes one byte
        // for the one page into `held`.
        let asked = unsafe { libc::mincore(page as *mut c_void, 1, &raw mut held) };
        if asked != 0 || held & 1 == 0 {
            return false;
        }
        if own == FIRST {
            // Something is in memory there: where the stack ends now, asked
            // only here, since it costs a read of the process's mappings.
            match grown(here) {
                Some(from) if from <= page => low = from,
                _ => return false,
            }
        }
        let from = low.next_multiple_of(BLOCK);
        // Not below `page`, which is not below `from`: `keep <= reached`.
        let top = (here - keep) & !(BLOCK - 1);
        // SAFETY: `[from, top)` lies in the calling thread's own stack, at
        // least 16 KiB below the frame running now, so no live frame, no red
        // zone and no frame of this call is in it (README).
        unsafe { libc::madvise(from as *mut c_void, top - from, libc::MADV_DONTNEED) == 0 }
    }

    /// **Where the first thread's stack ends now**: the lowest address of the
    /// mapping `here` lies in, which is `None` where that is not the stack.
    fn grown(here: usize) -> Option<usize> {
        let maps = std::fs::read_to_string("/proc/self/maps").ok()?;
        maps.lines().find_map(|line| {
            let (low, rest) = line.split_once('-')?;
            let (high, _) = rest.split_once(' ')?;
            let low = usize::from_str_radix(low, 16).ok()?;
            let high = usize::from_str_radix(high, 16).ok()?;
            let stack = line.ends_with("[stack]") && low <= here && here < high;
            stack.then_some(low)
        })
    }

    /// The calling thread's stack as the C library made it.
    fn measured() -> Option<(usize, usize)> {
        // `syscall`, as `gettid` would be linked into programs that never come
        // here, and Rust's std then takes it too.
        // SAFETY: both take nothing and answer a number.
        if unsafe { i64::from(libc::getpid()) == libc::syscall(libc::SYS_gettid) } {
            return Some(FIRST);
        }
        // SAFETY: `pthread_attr_t` is plain data, and all-zero is a value of it.
        let mut attr: libc::pthread_attr_t = unsafe { core::mem::zeroed() };
        // SAFETY: `pthread_self` is the calling thread, which lives, and
        // `attr` is a local of the type the call fills in.
        if unsafe { libc::pthread_getattr_np(libc::pthread_self(), &raw mut attr) } != 0 {
            return None;
        }
        let mut low = core::ptr::null_mut();
        let mut size = 0;
        // SAFETY: `attr` was filled in just above and both places are locals;
        // `destroy` is its one release.
        let asked = unsafe {
            let asked = libc::pthread_attr_getstack(&raw const attr, &raw mut low, &raw mut size);
            libc::pthread_attr_destroy(&raw mut attr);
            asked
        };
        (asked == 0).then_some((low as usize, low as usize + size))
    }
}

#[cfg(not(all(target_os = "linux", target_pointer_width = "64", not(miri))))]
mod system {
    /// Nothing to ask here: every page stays with the thread until it ends.
    pub fn give_back(_reached: usize, _keep: usize) -> bool {
        false
    }
}
