//! **SIGQUIT wakes one thread, and a slot a signal-time reader loads**
//! ([ADR-tasks-view-v1](../../../docs/specification/adr/adr-tasks-view-v1.md)
//! D3, D4, D6; ADR-platform-layer-v1): the platform half of a program's view
//! of its tasks. Every `unsafe` in this crate, and the argument for it, is
//! listed in `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]

use std::sync::atomic::{AtomicPtr, Ordering};

/// **An `Option<&'static T>` behind one atomic word** (D3): a task stores
/// where it waits with a relaxed store, and the dump thread loads it.
pub struct Slot<T: Sync + 'static>(AtomicPtr<T>);

impl<T: Sync + 'static> Slot<T> {
    /// An empty slot.
    pub const fn empty() -> Slot<T> {
        Slot(AtomicPtr::new(std::ptr::null_mut()))
    }

    /// Holds `value` from now on.
    pub fn set(&self, value: Option<&'static T>) {
        let ptr = value.map_or(std::ptr::null_mut(), |v| (v as *const T).cast_mut());
        self.0.store(ptr, Ordering::Relaxed);
    }

    /// What it holds.
    pub fn get(&self) -> Option<&'static T> {
        let ptr = self.0.load(Ordering::Relaxed);
        // SAFETY: only `set` stores here, a null or a pointer made from a
        // `&'static T`; `T: Sync`, so the shared reference may be read on
        // any thread, and its referent lives for the whole program.
        unsafe { ptr.as_ref() }
    }
}

/// **The pipe a `SIGQUIT` writes to** (D4): `wait` returns once per signal.
pub struct Quit {
    #[cfg(unix)]
    read: std::ffi::c_int,
}

impl Quit {
    /// Installs the handler; once per process.
    pub fn install() -> std::io::Result<Quit> {
        imp::install()
    }

    /// Blocks until a `SIGQUIT` arrived.
    pub fn wait(&self) -> std::io::Result<()> {
        imp::wait(self)
    }
}

#[cfg(unix)]
mod imp {
    use super::Quit;
    use std::ffi::c_int;
    use std::sync::atomic::{AtomicI32, Ordering};

    /// The pipe's writing end, set before the handler is installed.
    static WRITE: AtomicI32 = AtomicI32::new(-1);

    extern "C" fn on_quit(_: c_int) {
        let fd = WRITE.load(Ordering::Relaxed);
        if fd < 0 {
            return;
        }
        let saved = std::io::Error::last_os_error().raw_os_error();
        let byte = 1u8;
        // SAFETY: `write` is async-signal-safe; one byte from a local to the
        // descriptor `install` made. A full pipe drops it: a dump is pending.
        let _ = unsafe { libc::write(fd, (&byte as *const u8).cast(), 1) };
        if let Some(errno) = saved {
            set_errno(errno);
        }
    }

    #[cfg(any(target_os = "linux", target_os = "android"))]
    fn set_errno(value: c_int) {
        // SAFETY: the calling thread's own error number.
        unsafe { *libc::__errno_location() = value };
    }

    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    fn set_errno(value: c_int) {
        // SAFETY: the calling thread's own error number.
        unsafe { *libc::__error() = value };
    }

    pub(super) fn install() -> std::io::Result<Quit> {
        let mut fds: [c_int; 2] = [-1, -1];
        // SAFETY: `pipe` writes two descriptors into the array it is given.
        if unsafe { libc::pipe(fds.as_mut_ptr()) } != 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: `fcntl` on the descriptor `pipe` just gave.
        unsafe {
            let flags = libc::fcntl(fds[1], libc::F_GETFL);
            libc::fcntl(fds[1], libc::F_SETFL, flags | libc::O_NONBLOCK);
            libc::fcntl(fds[0], libc::F_SETFD, libc::FD_CLOEXEC);
            libc::fcntl(fds[1], libc::F_SETFD, libc::FD_CLOEXEC);
        }
        WRITE.store(fds[1], Ordering::Relaxed);
        // SAFETY: a zeroed `sigaction` is a valid one; its handler is
        // `on_quit`, its mask empty, `SA_RESTART` so no call of the program
        // sees `EINTR` from it.
        let installed = unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = on_quit as extern "C" fn(c_int) as libc::sighandler_t;
            action.sa_flags = libc::SA_RESTART;
            libc::sigemptyset(&mut action.sa_mask);
            libc::sigaction(libc::SIGQUIT, &action, std::ptr::null_mut())
        };
        if installed != 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Quit { read: fds[0] })
    }

    pub(super) fn wait(quit: &Quit) -> std::io::Result<()> {
        let mut byte = 0u8;
        loop {
            // SAFETY: one byte into a local, from the descriptor `install`
            // made, which is never closed.
            let read = unsafe { libc::read(quit.read, (&mut byte as *mut u8).cast(), 1) };
            if read == 1 {
                return Ok(());
            }
            let error = std::io::Error::last_os_error();
            if read < 0 && error.kind() == std::io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error);
        }
    }
}

#[cfg(windows)]
mod imp {
    use super::Quit;
    use std::sync::{Condvar, Mutex};

    /// Ctrl+Breaks not yet waited for. Windows runs a console handler on a
    /// thread of its own, not in a signal's context, so a lock is allowed.
    static ASKED: Mutex<u64> = Mutex::new(0);
    static RANG: Condvar = Condvar::new();

    const CTRL_BREAK_EVENT: u32 = 1;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn SetConsoleCtrlHandler(
            handler: Option<unsafe extern "system" fn(u32) -> i32>,
            add: i32,
        ) -> i32;
    }

    unsafe extern "system" fn on_break(kind: u32) -> i32 {
        if kind != CTRL_BREAK_EVENT {
            // Not handled: the next handler, the default one at the end,
            // takes Ctrl+C and the console's close as before.
            return 0;
        }
        let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        *asked += 1;
        RANG.notify_one();
        1
    }

    pub(super) fn install() -> std::io::Result<Quit> {
        // SAFETY: `on_break` has the signature `PHANDLER_ROUTINE` asks for
        // and lives for the whole program; `1` adds it to the list.
        if unsafe { SetConsoleCtrlHandler(Some(on_break), 1) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(Quit {})
    }

    pub(super) fn wait(_: &Quit) -> std::io::Result<()> {
        let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
        while *asked == 0 {
            asked = RANG.wait(asked).unwrap_or_else(|e| e.into_inner());
        }
        *asked -= 1;
        Ok(())
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    use super::Quit;

    pub(super) fn install() -> std::io::Result<Quit> {
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }

    pub(super) fn wait(_: &Quit) -> std::io::Result<()> {
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
    }
}

/// The slot's one `unsafe`, under Miri (ADR-218): what `set` stored, `get`
/// gives back, from this thread and another; empty again after `set(None)`.
#[cfg(test)]
mod tests {
    use super::Slot;

    static PLACE: &str = "a place";

    #[test]
    fn a_slot_gives_back_what_was_set() {
        static SLOT: Slot<&str> = Slot::empty();
        assert!(SLOT.get().is_none());
        SLOT.set(Some(&PLACE));
        assert_eq!(SLOT.get(), Some(&PLACE));
        let seen = std::thread::spawn(|| SLOT.get().copied())
            .join()
            .expect("the reader ends");
        assert_eq!(seen, Some(PLACE));
        SLOT.set(None);
        assert!(SLOT.get().is_none());
    }
}
