//! `std::io` - standard input.
//!
//! Part III 17.1 and [ADR-019](../../../docs/specification/adr/adr-019.md). A
//! stream is not a file, and the surface says so: no map, no seek, no length,
//! and no second read of the same bytes. `std::fs`'s zero-copy story rests on
//! pages that exist before the program asks for them; stdin's bytes do not
//! exist until they are read, so a program that wants views into its input owns
//! the buffer first.
//!
//! Neither function is `sync`: a read from a pipe is a suspension point, which
//! is exactly what the `sync` rule (Part II, 12.1) exists to keep out of a
//! `par_iter` body.
//!
//! **Whole-of-input reads suspend; a line at a time does not yet**
//! ([ADR-121](../../../docs/specification/adr/adr-121.md) D4).
//!
//! Since [ADR-055](../../../docs/specification/adr/adr-055.md) §6 step 3 these
//! signatures have said a read from here may pause, which is what a caller's
//! compiler reads and what makes the enclosing function `async`. The bodies did
//! not: the blocking read ran on the program's own thread, because a worker's
//! reply could not wake an executor parked on the ring and a future fed from one
//! had nowhere to come back to.
//!
//! ADR-121 D1 put the bell on the ring, so [`read`] and [`read_to_string`] are
//! now the read they always were, performed on an I/O worker and **awaited**.
//! There is still no second read shape and no ring path for a stream with no
//! size to `stat`, which is D4's own sentence: what changed is the park.
//!
//! **And [`lines`] has moved too**
//! ([ADR-172](../../../docs/specification/adr/adr-172.md) D4), which took a
//! decision about the *language* rather than a change to the runtime. A step of
//! it was an `Iterator::next`, and a suspension point inside one is
//! `while let Some(x) = s.next().await` below - so D1 decided that a `for` may
//! iterate something whose step pauses and writes that form, and [`Lines`] has
//! an inherent `async fn next` for it to write. The chunking is what keeps it
//! from costing more than it saves: a hop to a worker per *line* would be
//! slower than the blocking reader, so a buffer comes back at a time.

/// What a `std` call fails with ([ADR-280](../../../docs/specification/adr/adr-280.md) D5).
///
/// Part I 7.1's error type, for the library: an `enum` with payload, `impl
/// Error`, and variants a `catch` can tell apart. Until this existed every
/// `std` entry wrote `throws = ["?"]` — *something this compiler cannot name* —
/// which is the absence of an answer standing in for one, and it made
/// [ADR-023](../../../docs/specification/adr/adr-023.md) D1's set unusable for
/// every program that reads a file.
///
/// **It lives in `io` and is written out.** `use std::io` and
/// `io::IoError::NotFound(…)` is what a program that matches on it writes, which
/// is [ADR-313](../../../docs/specification/adr/adr-313.md) D3's rule applied
/// straight: what needs no prefix is Part I 1.3's list, and this is not on it.
/// `fs::read` throwing an `io` type is the cost, accepted: a program that only
/// *propagates* the failure names nothing, and one that takes it apart writes
/// the second `use`.
///
/// **Why these four.** D4 of [ADR-023](../../../docs/specification/adr/adr-023.md)
/// makes the variants of one error type **closed**, so each is a lasting
/// commitment and the list is short on purpose:
///
/// * `NotFound` is the specification's own — Appendix A.1 calls *a missing
///   file* the example of a recoverable error, and D6's worked output writes
///   `IoError::NotFound`;
/// * `PermissionDenied` is the other environmental failure a program acts on
///   **differently** rather than reports;
/// * `NotText` is `std`'s own rather than the operating system's: three places
///   here check UTF-8 and report `InvalidData`, and Part III 17.1 specifies the
///   check;
/// * `Other` is D4's **named residue** — *exhaustiveness degrades to "and
///   anything else"* — carrying what the operating system said.
///
/// **The payload is owned text and not a view.**
/// [ADR-023](../../../docs/specification/adr/adr-023.md) D10 says a path that
/// came from a buffer should travel as a view; that is the tether
/// ([ADR-tether-v1](../../../docs/specification/adr/adr-tether-v1.md)), which is not built,
/// and a lifetime on this type would reach every `std` signature. One
/// allocation on a path that is already failing is the honest price until then.
/// What an [`IoError`] from this module was about: a stream has no path, and
/// the name is what a message can say instead.
const STDIN: &str = "standard input";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IoError {
    /// It is not there. The payload is what was looked for, a file's name in
    /// the platform's own bytes (ADR-319 D7).
    NotFound(crate::fs::Path),
    /// It is there and this program may not have it.
    PermissionDenied(crate::fs::Path),
    /// The bytes are not text, and text in this language is UTF-8: where they
    /// came from, the bad line, its first bad byte and its line
    /// ([ADR-not-text-v1](../../../docs/specification/adr/adr-not-text-v1.md) D1).
    /// Boxed, so that the error stays pointer-sized (D1, ADR-023 D10): every
    /// step that may fail with it carries its size, the boxed payload costs
    /// only the failure path.
    NotText(Box<BadText>),
    /// **The name would leave the root it was given**
    /// ([ADR-108](../../../docs/specification/adr/adr-108.md) D3), and this is
    /// a refusal rather than a rewritten name: a program that quietly serves a
    /// *different* file than the one asked for is a worse bug than one that
    /// serves nothing.
    ///
    /// The payload is what was asked for, as it was asked for — the resolved
    /// name is not in it, because a message that printed where the name landed
    /// would tell whoever sent it what is on the machine.
    ///
    /// A case beside `NotFound` and not an error type of its own, which is what
    /// D3's *one case beside not found among the errors the entry already names*
    /// asks for: every path-taking entry already `throws = ["io::IoError"]`, so
    /// the root check adds no member to any program's failure set.
    Outside(crate::fs::Path),
    /// Everything else, as the operating system said it.
    Other(String),
}

impl IoError {
    /// What went wrong, in words: `Error`'s `message` (Part I 7.1), which is
    /// what the failure prints as. A block's text (#490), the `String` of a
    /// program.
    pub fn message(&self) -> crate::block::Text {
        crate::block::Text::from(self.to_string())
    }

    /// One of the language below's failures, told apart and given what it was
    /// about.
    ///
    /// `what` is the path, or the name of the stream: an operating system's
    /// error does not carry it, and *not found* without the thing that was not
    /// found is the message D3 calls a round trip to the user.
    ///
    /// A name keeps its bytes where the variant carries one; a message shows
    /// it (ADR-319 D6, D7).
    pub fn of(error: std::io::Error, what: impl AsRef<std::ffi::OsStr>) -> IoError {
        let what = std::path::Path::new(what.as_ref());
        // A name that left its root, found where the file was opened
        // (`fs::Named::open`).
        if error
            .get_ref()
            .is_some_and(|inner| inner.is::<crate::fs::Left>())
        {
            return IoError::Outside(what.to_path_buf());
        }
        match error.kind() {
            std::io::ErrorKind::NotFound => IoError::NotFound(what.to_path_buf()),
            std::io::ErrorKind::PermissionDenied => IoError::PermissionDenied(what.to_path_buf()),
            std::io::ErrorKind::InvalidData => {
                BadText::in_slice(what.display().to_string(), &[], 0)
            }
            _ => IoError::Other(format!("{}: {error}", what.display())),
        }
    }

    /// What was looked for, shown as text.
    pub fn what(&self) -> std::borrow::Cow<'_, str> {
        match self {
            IoError::NotFound(name) | IoError::PermissionDenied(name) | IoError::Outside(name) => {
                name.to_string_lossy()
            }
            IoError::NotText(bad) => bad.what.as_str().into(),
            IoError::Other(what) => what.into(),
        }
    }
}

impl std::fmt::Display for IoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IoError::NotFound(name) => {
                write!(f, "no such file or directory: {}", name.display())
            }
            IoError::PermissionDenied(name) => write!(f, "permission denied: {}", name.display()),
            IoError::NotText(bad) => match bad.line {
                Some(line) => write!(
                    f,
                    "not valid UTF-8: {}:{line} (byte {})",
                    bad.what, bad.offset
                ),
                None => write!(f, "not valid UTF-8: {} (byte {})", bad.what, bad.offset),
            },
            IoError::Outside(name) => {
                write!(
                    f,
                    "the name leaves the root it was given: {}",
                    name.display()
                )
            }
            IoError::Other(what) => f.write_str(what),
        }
    }
}

impl std::error::Error for IoError {}

/// **Where bytes that are not text were, and what they were**
/// ([ADR-not-text-v1](../../../docs/specification/adr/adr-not-text-v1.md) D1):
/// `NotText`'s payload.
///
/// `what` is where the bytes came from (a file's name, `standard input`),
/// `bytes` the line that holds the first bad byte, from after the previous
/// `\n` up to and without its own, `offset` that byte's position from the
/// start of the input, counted from 0, and `line` its line, counted from 1,
/// `None` where a stream was read with `numbered: false` (D4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadText {
    pub what: String,
    pub bytes: crate::bytes::Bytes,
    pub offset: i64,
    pub line: Option<i64>,
}

impl BadText {
    /// **In an input held whole as a `Bytes`**, its first bad byte at `at`:
    /// the line around it as a view of the input, and its line counted now,
    /// on the failure path (D2), so the success path counts nothing: the
    /// `NotText` failure.
    #[cold]
    pub fn in_whole(what: impl Into<String>, input: &crate::bytes::Bytes, at: usize) -> IoError {
        let (from, to, line) = line_around(input.as_slice(), at);
        IoError::NotText(Box::new(BadText {
            what: what.into(),
            bytes: input.cut(from..to),
            offset: at.min(input.len()) as i64,
            line: Some(line),
        }))
    }

    /// **In bytes held whole that are no shared buffer** (a slice, a name):
    /// as [`BadText::in_whole`], the line copied, on the failure path only.
    #[cold]
    pub fn in_slice(what: impl Into<String>, input: &[u8], at: usize) -> IoError {
        let (from, to, line) = line_around(input, at);
        IoError::NotText(Box::new(BadText {
            what: what.into(),
            bytes: crate::bytes::Bytes::from(&input[from..to]),
            offset: at.min(input.len()) as i64,
            line: Some(line),
        }))
    }

    /// **A line of a stream that is not text**: the line `buffer[from..to]`
    /// (without its line ending), where the stream's input starts the buffer
    /// (`start`), and the lines that ended before the buffer where they were
    /// counted (D3, D4). The line is copied: the stream's buffer is read into
    /// again. Out of line, so the step that reads a line carries none of it.
    #[cold]
    #[inline(never)]
    fn in_stream(
        buffer: &[u8],
        from: usize,
        to: usize,
        start: u64,
        before: Option<i64>,
    ) -> IoError {
        let line = &buffer[from..to];
        let bad = std::str::from_utf8(line)
            .err()
            .map_or(0, |e| e.valid_up_to());
        IoError::NotText(Box::new(BadText {
            what: STDIN.to_string(),
            bytes: crate::bytes::Bytes::from(line),
            offset: (start + (from + bad) as u64) as i64,
            line: before.map(|n| n + newlines_in(&buffer[..from]) + 1),
        }))
    }
}

/// The line of `input` that holds byte `at`, as the range of its bytes
/// without its `\n`, and its line, counted from 1.
fn line_around(input: &[u8], at: usize) -> (usize, usize, i64) {
    let at = at.min(input.len());
    let from = memchr::memrchr(b'\n', &input[..at]).map_or(0, |n| n + 1);
    let to = memchr::memchr(b'\n', &input[at..]).map_or(input.len(), |n| at + n);
    let line = memchr::memchr_iter(b'\n', &input[..from]).count() as i64 + 1;
    (from, to, line)
}

/// How many lines `bytes` ends: its `\n`s, counted in 64 byte lanes that
/// the build vectorizes (a compare and an add a vector, at every CPU level),
/// the lanes summed once every 255 blocks, before one can overflow, and never
/// a step a newline (ADR-not-text-v1 D3).
fn newlines_in(bytes: &[u8]) -> i64 {
    const LANES: usize = 64;
    fn add(lanes: &mut [u8; LANES], block: &[u8; LANES]) {
        for i in 0..LANES {
            lanes[i] = lanes[i].wrapping_add(u8::from(block[i] == b'\n'));
        }
    }
    fn total(lanes: [u8; LANES]) -> i64 {
        lanes.iter().map(|&k| i64::from(k)).sum()
    }
    let mut n = 0_i64;
    let (runs, rest) = bytes.as_chunks::<{ LANES * 255 }>();
    for run in runs {
        let mut lanes = [0_u8; LANES];
        for block in run.as_chunks::<LANES>().0 {
            add(&mut lanes, block);
        }
        n += total(lanes);
    }
    let mut lanes = [0_u8; LANES];
    let (blocks, tail) = rest.as_chunks::<LANES>();
    for block in blocks {
        add(&mut lanes, block);
    }
    n += total(lanes);
    for &b in tail {
        n += i64::from(b == b'\n');
    }
    n
}

/// **`println`, `print`, `eprintln` and `eprint`**
/// ([ADR-392](../../../docs/specification/adr/adr-392.md)): a failed write to
/// standard output or standard error is an [`IoError`], never a panic (Rust's
/// `println!` panics on a closed pipe). The program's text arrives as
/// `format_args!`, which the emitter writes from the call's argument.
///
/// Standard output goes through the process's buffer
/// ([ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)):
/// by line at a terminal, by block elsewhere, emptied before the program
/// waits ([`out_point`]).
pub fn println(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    out_written(args, true)
}

/// [`println`] without the line end.
pub fn print(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    out_written(args, false)
}

/// [`println`] to standard error, which is not buffered (D4): standard
/// output is emptied first, so the two keep the order they were written in
/// (D3.3).
pub fn eprintln(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    out_point();
    written(std::io::stderr().lock(), args, true, STDERR)
}

/// [`print`] to standard error.
pub fn eprint(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    out_point();
    written(std::io::stderr().lock(), args, false, STDERR)
}

const STDOUT: &str = "standard output";
const STDERR: &str = "standard error";

/// One print: the text, then the line end where asked, under one lock, so two
/// tasks' lines do not interleave.
fn written(
    mut to: impl std::io::Write,
    args: std::fmt::Arguments<'_>,
    newline: bool,
    what: &str,
) -> Result<(), IoError> {
    // **The text, then the line end, each written once**: the line end is
    // not a second format around the first, which walked every argument
    // through two formatters.
    let mut wrote = to.write_fmt(args);
    if newline && wrote.is_ok() {
        wrote = to.write_all(b"\n");
    }
    wrote.map_err(|error| print_error(error, what))
}

/// **Bytes printed as they are** (ADR-019 D7, ADR-319 D4): `print(b)` of
/// `Bytes` and a file's name, to standard output or standard error, through the
/// buffer text goes through, with a newline where the call says so, under one
/// lock.
pub fn print_bytes(bytes: &[u8], to_err: bool, newline: bool) -> Result<(), IoError> {
    match to_err {
        true => {
            use std::io::Write;
            out_point();
            let mut to = std::io::stderr().lock();
            let mut wrote = to.write_all(bytes);
            if newline && wrote.is_ok() {
                wrote = to.write_all(b"\n");
            }
            wrote.map_err(|error| print_error(error, STDERR))
        }
        false => out_append(bytes, newline),
    }
}

/// A failed write's error: the stream's name and what the operating system
/// said, `standard output: Broken pipe (os error 32)`.
pub(crate) fn print_error(error: std::io::Error, what: &str) -> IoError {
    IoError::Other(format!("{what}: {error}"))
}

/// **Standard output's buffers**
/// ([ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)
/// D5): one per thread that prints, 8 KiB, which `print` and `println` format
/// straight into, with no lock shared between threads and no staging copy.
/// Thread-held, process-wide state, so it is the runtime's and not Nikaia's
/// (ADR-281 D32: the language has no global mutable data); the API over it,
/// `io::stdout()` and `io::Buffering`, is Nikaia (`runtime/stdout.nika`).
///
/// A thread reaches its buffer through [`MINE`], the points that empty every
/// thread's buffer (a child's start, D3.4; the program's end, D3.5) through
/// [`SLOTS`]. The buffer's own lock is the only thing two threads ever meet
/// on, and only at those points: its thread takes it uncontended at each call,
/// another thread to empty it. The descriptor is under [`FD`], taken only when
/// a buffer is emptied (D5.5).
struct Slot {
    buf: std::sync::Mutex<Buf>,
    /// [`IDLE`], or its thread inside a call ([`CALL`]), with text of a print
    /// nested in it staged in [`NESTED`] ([`CALL_NESTED`]). Only the thread
    /// that has the buffer writes it, so it reads it exactly; atomic only to
    /// be shared, never contended.
    state: std::sync::atomic::AtomicU8,
}

/// One thread's buffer and where the unit in progress began (D5.2, D5.3).
struct Buf {
    /// What was written and not yet emptied; never less than [`OUT_SIZE`] of
    /// memory once made, so a call's common case is a copy and nothing more.
    bytes: Vec<u8>,
    /// Inside a call, where its text began.
    in_call: bool,
    call_start: usize,
    /// How deep in `whole` blocks (D5.3), and where the outermost began.
    whole: u32,
    whole_start: usize,
    /// The unit in progress outgrew the buffer and holds the descriptor: it
    /// writes through to its end (D5.2, D5.3).
    holding: bool,
    /// A failure at a point that is no call of the program, thrown by this
    /// thread's next `print`, `println` or `flush` (D6).
    kept: Option<std::io::Error>,
}

/// How much a buffer holds before it is emptied (D5.1: not part of the
/// contract).
const OUT_SIZE: usize = 8192;

/// A piece of a call this long is not copied: it goes out with the buffer in
/// one `writev` (D5.1).
const OUT_UNCOPIED: usize = 4096;

/// How far a `whole` block grows its buffer before it takes the descriptor
/// and writes through (D5.3: a bound of `std`'s, not part of the contract).
const OUT_WHOLE: usize = 1 << 20;

thread_local! {
    /// This thread's buffer, taken at its first print and given back at the
    /// thread's end ([`out_thread_ended`]).
    static MINE: std::cell::Cell<Option<&'static Slot>> = const { std::cell::Cell::new(None) };
    /// **A print reached from inside a print on this thread** (a `Display`
    /// that prints, D5.1): its text, which the outer call puts before its own.
    static NESTED: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

const IDLE: u8 = 0;
const CALL: u8 = 1;
const CALL_NESTED: u8 = 2;

/// Whether this thread is inside a call of its own (a `Display` that prints
/// or writes to standard error).
fn inside() -> bool {
    MINE.get().is_some_and(Slot::inside)
}

/// The descriptor let go by the buffer `id` if it holds it.
fn fd_let_go(id: usize) {
    let mut fd = FD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if fd.holder == id {
        fd.holder = 0;
        drop(fd);
        FD_FREE.notify_all();
    }
}

/// **The registry of the threads' buffers** (D5.5): those in use, and those
/// of threads that ended, for the next thread that prints. A buffer is made
/// once and lives as long as the process (its memory is reused, never given
/// back), so a thread reaches it without a count.
static SLOTS: std::sync::Mutex<Registry> = std::sync::Mutex::new(Registry {
    used: Vec::new(),
    free: Vec::new(),
});

struct Registry {
    used: Vec<&'static Slot>,
    free: Vec<&'static Slot>,
}

/// The registry's lock, poison ignored, as every lock here: a print that
/// panicked left bytes, not a broken invariant.
fn slots() -> std::sync::MutexGuard<'static, Registry> {
    SLOTS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// This thread's buffer, taken at its first print.
#[inline]
fn mine() -> &'static Slot {
    match MINE.get() {
        Some(slot) => slot,
        None => mine_made(),
    }
}

#[cold]
#[inline(never)]
fn mine_made() -> &'static Slot {
    let mut registry = slots();
    let slot = registry.free.pop().unwrap_or_else(|| {
        Box::leak(Box::new(Slot {
            buf: std::sync::Mutex::new(Buf {
                bytes: Vec::with_capacity(OUT_SIZE),
                in_call: false,
                call_start: 0,
                whole: 0,
                whole_start: 0,
                holding: false,
                kept: None,
            }),
            state: std::sync::atomic::AtomicU8::new(IDLE),
        }))
    });
    registry.used.push(slot);
    MINE.set(Some(slot));
    slot
}

/// The buffers in use, outside the registry's lock.
fn every() -> Vec<&'static Slot> {
    slots().used.clone()
}

impl Slot {
    /// The buffer, poison ignored.
    #[inline]
    fn lock(&self) -> std::sync::MutexGuard<'_, Buf> {
        match self.buf.lock() {
            Ok(buf) => buf,
            Err(poisoned) => self.recovered(poisoned.into_inner()),
        }
    }

    /// **The buffer after a panic of its thread inside a call**: the call's
    /// text dropped, a descriptor it held let go, the thread out of the call.
    /// Only memory of the process, nothing written (ADR-348 D2).
    #[cold]
    #[inline(never)]
    fn recovered<'a>(
        &self,
        mut buf: std::sync::MutexGuard<'a, Buf>,
    ) -> std::sync::MutexGuard<'a, Buf> {
        self.buf.clear_poison();
        if buf.in_call {
            buf.in_call = false;
            self.set_state(IDLE);
            match buf.holding {
                true => {
                    buf.holding = false;
                    let all = buf.bytes.len();
                    buf.dropped(all);
                    fd_let_go(self.id());
                }
                false => {
                    let at = buf.call_start;
                    buf.bytes.truncate(at);
                }
            }
        }
        buf
    }

    /// Whether its thread is inside a call: during the call the lock is held
    /// and not poisoned; after a panic in it, poisoned.
    fn inside(&self) -> bool {
        self.state() != IDLE && !self.buf.is_poisoned()
    }

    #[inline]
    fn state(&self) -> u8 {
        self.state.load(std::sync::atomic::Ordering::Relaxed)
    }

    #[inline]
    fn set_state(&self, state: u8) {
        self.state
            .store(state, std::sync::atomic::Ordering::Relaxed);
    }

    /// What the descriptor's lock knows this buffer by.
    fn id(&self) -> usize {
        std::ptr::from_ref(self) as usize
    }
}

/// **Standard output's descriptor**, a copy taken at the first write so that
/// a write is one system call; the lock a buffer is emptied under (D5.5: a
/// pipe write of more than 4096 bytes is not atomic). `holder` is the buffer
/// whose unit writes through (D5.2, D5.3): the others wait for its end.
struct Fd {
    file: Option<std::fs::File>,
    holder: usize,
}

static FD: std::sync::Mutex<Fd> = std::sync::Mutex::new(Fd {
    file: None,
    holder: 0,
});

/// Rung when a unit that wrote through lets the descriptor go.
static FD_FREE: std::sync::Condvar = std::sync::Condvar::new();

/// The descriptor, for the buffer `id`, once no other unit writes through.
fn fd(id: usize) -> std::sync::MutexGuard<'static, Fd> {
    let mut fd = FD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    while fd.holder != 0 && fd.holder != id {
        fd = FD_FREE
            .wait(fd)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
    }
    fd
}

impl Fd {
    /// The descriptor, taken at the first write; `Auto` decided then (D1).
    fn file(&mut self) -> std::io::Result<&mut std::fs::File> {
        use std::os::fd::AsFd;
        if self.file.is_none() {
            let out = std::io::stdout();
            by_line();
            // Rust's own buffer is emptied first, so what `std`'s Rust wrote
            // with `print!` keeps its place.
            let _ = std::io::Write::flush(&mut out.lock());
            self.file = Some(std::fs::File::from(out.as_fd().try_clone_to_owned()?));
        }
        match self.file.as_mut() {
            Some(file) => Ok(file),
            None => unreachable!("the descriptor was taken just above"),
        }
    }

    /// The pieces, in order, in as few `writev` calls as the system takes.
    fn write(&mut self, pieces: &[&[u8]]) -> std::io::Result<()> {
        use std::io::Write;
        let file = self.file()?;
        let mut slices: Vec<std::io::IoSlice<'_>> = pieces
            .iter()
            .filter(|piece| !piece.is_empty())
            .map(|piece| std::io::IoSlice::new(piece))
            .collect();
        let mut left = &mut slices[..];
        while !left.is_empty() {
            match file.write_vectored(left) {
                Ok(0) => return Err(std::io::ErrorKind::WriteZero.into()),
                Ok(n) => std::io::IoSlice::advance_slices(&mut left, n),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

/// `MODE`'s values: `Auto` not yet decided, by line, by block (D1).
const AUTO: u8 = 0;
const LINE: u8 = 1;
const BLOCK: u8 = 2;

/// **The buffering mode** (D1), one for the process: `io::stdout().buffering`
/// sets it, the first write decides `Auto`.
static MODE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(AUTO);

/// Whether every call is emptied at its end (D1 `Line`, D5.4); `Auto`
/// decided where undecided, by the Nikaia rule (`runtime/stdout.nika`).
#[inline]
fn by_line() -> bool {
    match MODE.load(std::sync::atomic::Ordering::Relaxed) {
        LINE => true,
        BLOCK => false,
        _ => by_line_decided(),
    }
}

#[cold]
#[inline(never)]
fn by_line_decided() -> bool {
    use std::io::IsTerminal;
    use std::sync::atomic::Ordering;
    let line = crate::runtime::line_buffered(
        &crate::runtime::Buffering::Auto,
        std::io::stdout().is_terminal(),
    );
    let mode = if line { LINE } else { BLOCK };
    let _ = MODE.compare_exchange(AUTO, mode, Ordering::Relaxed, Ordering::Relaxed);
    MODE.load(Ordering::Relaxed) == LINE
}

impl Buf {
    /// Where an emptying may cut: before the unit in progress, a call or a
    /// `whole` block (D5.2, D5.3), or everything once the unit holds the
    /// descriptor and writes through.
    fn cut(&self) -> usize {
        match (self.holding, self.whole > 0, self.in_call) {
            (true, _, _) => self.bytes.len(),
            (false, true, _) => self.whole_start,
            (false, false, true) => self.call_start,
            (false, false, false) => self.bytes.len(),
        }
    }

    /// What lies before the unit in progress, written in one `write` under
    /// the descriptor's lock; gone afterwards whether or not it failed, so a
    /// failure is thrown once and not again at every point.
    fn empty(&mut self, id: usize) -> std::io::Result<()> {
        let cut = self.cut();
        if cut == 0 {
            return Ok(());
        }
        let wrote = fd(id).write(&[&self.bytes[..cut]]);
        self.dropped(cut);
        wrote
    }

    /// The first `cut` bytes gone, the starts moved with the rest.
    fn dropped(&mut self, cut: usize) {
        match cut == self.bytes.len() {
            true => self.bytes.clear(),
            false => {
                self.bytes.drain(..cut);
            }
        }
        self.call_start = self.call_start.saturating_sub(cut);
        self.whole_start = self.whole_start.saturating_sub(cut);
    }

    /// **A piece that does not fit** (D5.2, D5.3): what came before the unit
    /// is emptied first; then the piece is appended where it fits, a `whole`
    /// block grows up to [`OUT_WHOLE`]; else the unit takes the descriptor and
    /// writes through to its end, the buffer and the piece in one `writev`.
    #[cold]
    #[inline(never)]
    fn spill(&mut self, id: usize, data: &[u8]) -> std::io::Result<()> {
        if self.holding {
            if self.bytes.len() + data.len() <= OUT_SIZE {
                self.bytes.extend_from_slice(data);
                return Ok(());
            }
            let wrote = fd(id).write(&[&self.bytes, data]);
            let all = self.bytes.len();
            self.dropped(all);
            return wrote;
        }
        let unit = match self.whole > 0 {
            true => self.whole_start,
            false => self.call_start,
        };
        if unit > 0 {
            self.empty(id)?;
        }
        let fits = self.bytes.len() + data.len()
            <= match self.whole > 0 {
                true => OUT_WHOLE,
                false => OUT_SIZE,
            };
        if fits && data.len() < OUT_UNCOPIED {
            self.bytes.extend_from_slice(data);
            return Ok(());
        }
        let mut fd = fd(id);
        fd.holder = id;
        self.holding = true;
        let wrote = fd.write(&[&self.bytes, data]);
        let all = self.bytes.len();
        self.dropped(all);
        wrote
    }

    /// **The end of a unit** (D5.2-D5.4): one that wrote through writes the
    /// rest and lets the descriptor go; by line, the buffer is emptied.
    fn unit_ended(&mut self, id: usize) -> std::io::Result<()> {
        if self.holding {
            let mut fd = fd(id);
            let wrote = fd.write(&[&self.bytes]);
            self.bytes.clear();
            self.call_start = 0;
            self.whole_start = 0;
            self.holding = false;
            fd.holder = 0;
            drop(fd);
            FD_FREE.notify_all();
            return wrote;
        }
        match by_line() {
            true => self.empty(id),
            false => Ok(()),
        }
    }
}

/// **What a print writes into**: the thread's buffer ([`Buffered`]) or, for a
/// print nested in another, memory of its own ([`Staged`]).
trait Put: std::fmt::Write {
    fn put(&mut self, data: &[u8]) -> std::fmt::Result;
}

/// **What a print writes**: formatted text or bytes as they are.
trait Fill {
    fn fill<W: Put>(self, into: &mut W) -> std::fmt::Result;
}

impl Fill for std::fmt::Arguments<'_> {
    #[inline]
    fn fill<W: Put>(self, into: &mut W) -> std::fmt::Result {
        std::fmt::write(into, self)
    }
}

impl Fill for &[u8] {
    fn fill<W: Put>(self, into: &mut W) -> std::fmt::Result {
        into.put(self)
    }
}

/// **The formatter's target**: the thread's buffer, appended to in place.
struct Buffered<'a> {
    buf: &'a mut Buf,
    id: usize,
    /// A failed write while the call spilled, thrown at its end.
    failed: Option<std::io::Error>,
}

impl Put for Buffered<'_> {
    #[inline]
    fn put(&mut self, data: &[u8]) -> std::fmt::Result {
        if self.buf.bytes.len() + data.len() <= OUT_SIZE {
            self.buf.bytes.extend_from_slice(data);
            return Ok(());
        }
        match self.buf.spill(self.id, data) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.failed = Some(error);
                Err(std::fmt::Error)
            }
        }
    }
}

impl std::fmt::Write for Buffered<'_> {
    #[inline]
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.put(text.as_bytes())
    }
}

/// A nested print's text, staged before it goes in front of the outer call's.
struct Staged(Vec<u8>);

impl Put for Staged {
    fn put(&mut self, data: &[u8]) -> std::fmt::Result {
        self.0.extend_from_slice(data);
        Ok(())
    }
}

impl std::fmt::Write for Staged {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.put(text.as_bytes())
    }
}

/// **One print to standard output** (D5.1, D5.2): formatted straight into the
/// thread's buffer, the line end after it, and at its end the unit's end. A
/// failure kept from a point (D6) is thrown first.
#[inline(always)]
fn out_written(args: std::fmt::Arguments<'_>, newline: bool) -> Result<(), IoError> {
    out_call(args, newline)
}

/// [`out_written`] of bytes as they are (`print_bytes`).
fn out_append(data: &[u8], newline: bool) -> Result<(), IoError> {
    out_call(data, newline)
}

#[inline(always)]
fn out_call(what: impl Fill, newline: bool) -> Result<(), IoError> {
    let Some(slot) = MINE.get() else {
        return out_first(what, newline);
    };
    match slot.buf.try_lock() {
        Ok(buf) => out_locked(slot, buf, what, newline),
        Err(_) => out_contended(slot, what, newline),
    }
}

/// **A call on its thread's buffer, locked** (D5.1, D5.2). No guard of its
/// own: a panic in a `Display` leaves the lock poisoned and the slot inside
/// the call, and whoever locks it next drops the call's text
/// ([`Slot::recovered`]).
#[inline(always)]
fn out_locked(
    slot: &'static Slot,
    mut buf: std::sync::MutexGuard<'static, Buf>,
    what: impl Fill,
    newline: bool,
) -> Result<(), IoError> {
    if buf.kept.is_some() {
        return out_kept(buf);
    }
    buf.in_call = true;
    buf.call_start = buf.bytes.len();
    slot.set_state(CALL);
    let mut into = Buffered {
        buf: &mut buf,
        id: slot.id(),
        failed: None,
    };
    let mut formatted = what.fill(&mut into);
    if newline && formatted.is_ok() {
        formatted = into.put(b"\n");
    }
    let failed = into.failed;
    // The common end: by block, nothing nested, outside `whole`.
    if formatted.is_ok()
        && slot.state() == CALL
        && !buf.holding
        && buf.whole == 0
        && MODE.load(std::sync::atomic::Ordering::Relaxed) == BLOCK
    {
        buf.in_call = false;
        slot.set_state(IDLE);
        return Ok(());
    }
    out_ended_call(slot, &mut buf, formatted, failed)
}

/// A failure kept from a point, thrown by this call (D6).
#[cold]
#[inline(never)]
fn out_kept(mut buf: std::sync::MutexGuard<'_, Buf>) -> Result<(), IoError> {
    let kept = buf
        .kept
        .take()
        .unwrap_or_else(|| std::io::Error::other("kept"));
    Err(print_error(kept, STDOUT))
}

/// The thread's first print: its buffer taken, then the call.
#[cold]
#[inline(never)]
fn out_first(what: impl Fill, newline: bool) -> Result<(), IoError> {
    let slot = mine_made();
    out_locked(slot, slot.lock(), what, newline)
}

/// **The buffer's lock was not free**: this thread is inside a call of its
/// own (a print nested in a `Display`, D5.1), another thread empties it
/// (D5.5), or a call of this thread panicked.
#[cold]
#[inline(never)]
fn out_contended(slot: &'static Slot, what: impl Fill, newline: bool) -> Result<(), IoError> {
    if slot.inside() {
        return out_nested(slot, what, newline);
    }
    out_locked(slot, slot.lock(), what, newline)
}

/// **The call's end** off the common case (D5.2): what a print nested in it
/// wrote goes before its text, then the unit ends unless a `whole` block goes
/// on.
#[cold]
#[inline(never)]
fn out_ended_call(
    slot: &Slot,
    buf: &mut Buf,
    formatted: std::fmt::Result,
    failed: Option<std::io::Error>,
) -> Result<(), IoError> {
    let nested = slot.state() == CALL_NESTED;
    slot.set_state(IDLE);
    if nested {
        let text = NESTED.with(|nested| std::mem::take(&mut *nested.borrow_mut()));
        let at = buf.call_start;
        buf.bytes.splice(at..at, text);
    }
    let wrote = match (formatted, failed) {
        (_, Some(error)) => Err(error),
        (Err(_), None) => {
            if !buf.holding {
                buf.bytes.truncate(buf.call_start);
            }
            Err(std::io::Error::other("formatter error"))
        }
        (Ok(()), None) => Ok(()),
    };
    buf.in_call = false;
    let ended = match buf.whole {
        0 => buf.unit_ended(slot.id()),
        _ => Ok(()),
    };
    wrote.and(ended).map_err(|error| print_error(error, STDOUT))
}

/// **A print reached from inside a print on the same thread** (D5.1): a
/// `Display` that prints. Its text is staged; the outer call puts it before
/// its own.
#[cold]
#[inline(never)]
fn out_nested(slot: &Slot, what: impl Fill, newline: bool) -> Result<(), IoError> {
    let mut text = Staged(Vec::new());
    if what.fill(&mut text).is_err() {
        return Err(print_error(
            std::io::Error::other("formatter error"),
            STDOUT,
        ));
    }
    if newline {
        text.0.push(b'\n');
    }
    NESTED.with(|nested| {
        let mut nested = nested.borrow_mut();
        // The first print nested in this call: what a call that panicked
        // left is not its.
        if slot.state() == CALL {
            nested.clear();
        }
        nested.extend_from_slice(&text.0);
    });
    slot.set_state(CALL_NESTED);
    Ok(())
}

/// **A point of D3 on this thread that is no call of the program** (D5.5): a
/// thread about to park, a blocking read of standard input, standard error
/// about to be written, a panic (D5.6). This thread's buffer is emptied up to
/// the unit in progress; a failure is kept for its next `print`, `println` or
/// `flush` (D6). A thread that never printed costs a test; inside a call of
/// its own (a `Display` that writes to standard error) the buffer is the
/// call's, and the call's end empties it where it would.
pub(crate) fn out_point() {
    if inside() {
        return;
    }
    if let Some(slot) = MINE.get() {
        kept_on_failure(slot);
    }
}

/// **A panic on this thread** (D5.6), before its message on standard error:
/// the point of [`out_point`]. Inside a call (a `Display` that panicked) a
/// descriptor the call holds is let go, since another thread may wait for it
/// (D5.2); the call's text is dropped by the next lock of the buffer.
pub(crate) fn out_panicked() {
    match MINE.get() {
        Some(slot) if slot.inside() => fd_let_go(slot.id()),
        Some(slot) => kept_on_failure(slot),
        None => {}
    }
}

/// The buffer emptied, a failure kept (the first one) for its thread (D6).
fn kept_on_failure(slot: &Slot) {
    let mut buf = slot.lock();
    if let Err(error) = buf.empty(slot.id())
        && buf.kept.is_none()
    {
        buf.kept = Some(error);
    }
}

/// **Every thread's buffer emptied** (D5.5): before a child process starts
/// (D3.4), and at an end that is not `main`'s return (a library's
/// `shutdown`, a panic leaving `main`). Each failure is kept for its thread.
pub(crate) fn out_every() {
    let inside = inside();
    let mine = MINE.get().map(Slot::id);
    let all = every();
    // Inside a call its own buffer is locked by this thread: it may hold.
    let holding = inside || MINE.get().is_some_and(|own| own.lock().holding);
    for slot in all {
        if inside && Some(slot.id()) == mine {
            continue;
        }
        // A thread whose unit writes through holds the descriptor; another
        // thread waits for it with its own buffer locked, so the holder
        // passes over a buffer it cannot take (its thread is mid-call).
        if holding && Some(slot.id()) != mine {
            if let Ok(mut buf) = slot.buf.try_lock()
                && let Err(error) = buf.empty(slot.id())
                && buf.kept.is_none()
            {
                buf.kept = Some(error);
            }
            continue;
        }
        kept_on_failure(slot);
    }
}

/// **A runtime thread that ends empties its own buffer** (D5.5), as a step of
/// its end, and takes it out of the registry; a failure is thrown at the
/// program's end ([`out_ended`]), there being no next call to throw it.
pub(crate) fn out_thread_ended() {
    let Some(slot) = MINE.get() else {
        return;
    };
    let failed = {
        let mut buf = slot.lock();
        buf.whole = 0;
        buf.kept.take().map_or_else(|| buf.empty(slot.id()), Err)
    };
    if let Err(error) = failed {
        ENDED
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get_or_insert(error);
    }
    let mut registry = slots();
    registry.used.retain(|other| !std::ptr::eq(*other, slot));
    registry.free.push(slot);
    MINE.set(None);
}

/// A failure of a thread that ended, thrown at the program's end (D6).
static ENDED: std::sync::Mutex<Option<std::io::Error>> = std::sync::Mutex::new(None);

/// **`io::stdout().flush()`** (D2): the calling thread's buffer, written now;
/// a failure kept from a point is thrown first. The platform write under the
/// Nikaia method (`runtime/stdout.nika`, ADR-platform-layer-v1).
pub fn out_flush() -> Result<(), IoError> {
    if inside() {
        return Ok(());
    }
    let slot = mine();
    let mut buf = slot.lock();
    let wrote = buf.kept.take().map_or_else(|| buf.empty(slot.id()), Err);
    wrote.map_err(|error| print_error(error, STDOUT))
}

/// **The mode `io::stdout().buffering(mode)` sets** (D1): `Some(true)` by
/// line, `Some(false)` by block, `None` for `Auto`, which the next write
/// decides; stored, nothing more. What a mode means and that the buffer is
/// emptied first are the Nikaia method's (`runtime/stdout.nika`).
pub fn out_set(line: Option<bool>) {
    let mode = match line {
        None => AUTO,
        Some(true) => LINE,
        Some(false) => BLOCK,
    };
    MODE.store(mode, std::sync::atomic::Ordering::Relaxed);
}

/// **A `whole` block begins** (D5.3): the calls until its end are one unit.
pub fn out_whole_begin() {
    let mut buf = mine().lock();
    if buf.whole == 0 {
        buf.whole_start = buf.bytes.len();
    }
    buf.whole += 1;
}

/// **A `whole` block ends** (D5.3), by its end or by a throw: the unit is
/// complete; one that wrote through lets the descriptor go, by line it is
/// emptied (D5.4). A failure there is thrown.
pub fn out_whole_end() -> Result<(), IoError> {
    let slot = mine();
    let mut buf = slot.lock();
    buf.whole = buf.whole.saturating_sub(1);
    let wrote = match buf.whole {
        0 => buf.unit_ended(slot.id()),
        _ => Ok(()),
    };
    wrote.map_err(|error| print_error(error, STDOUT))
}

/// **The end of the program** (D3.5): every thread's buffer written, as a
/// step of the runtime's end path (`rt::Started::finish`), not a `Drop`
/// (ADR-348 D2). A failure there, or one kept and not yet thrown, ends the
/// program as an `io::IoError` leaving `main` does (D6).
pub fn out_ended() {
    let all = every();
    let mut failed = ENDED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    for slot in all {
        let mut buf = slot.lock();
        let wrote = buf.kept.take().map_or_else(|| buf.empty(slot.id()), Err);
        if let Err(error) = wrote {
            failed.get_or_insert(error);
        }
    }
    if let Some(error) = failed {
        let thrown = crate::error::Thrown::from(print_error(error, STDOUT));
        eprintln!("Error: {thrown:?}");
        std::process::exit(1);
    }
}

/// All of standard input, as text.
///
/// UTF-8 validated, for the reason `fs::read_to_string` validates: a parser
/// handed bytes that are not text would find that out one view at a time, and a
/// frame boundary is a string.
///
/// Reading it a second time yields what the operating system says, which is
/// nothing.
pub async fn read_to_string() -> Result<crate::block::Text, IoError> {
    let bytes = crate::rt::io::stdin_whole()
        .await
        .map_err(|e| IoError::of(e, STDIN))?;
    // The same failure `std`'s own `read_to_string` reports, under the name
    // this library gives it: a stream that is not text is `NotText` and not a
    // lossy string. The checked text is a block's, the same memory (#490).
    String::from_utf8(bytes)
        .map(crate::block::Text::from)
        .map_err(|e| {
            let at = e.utf8_error().valid_up_to();
            BadText::in_whole(STDIN, &crate::bytes::Bytes::from(e.into_bytes()), at)
        })
}

/// All of standard input, as bytes.
///
/// The half for input that is not text - and the one that says what
/// `read_to_string` is doing, since the only difference is the check.
///
/// A program's `Vec[u8]` is a block's list ([`crate::block::List`]), so the
/// bytes are handed over as one, the same memory: a plain `Vec` here was a
/// rustc error wherever the result met a `Vec[u8]` the program declared
/// (#1619).
pub async fn read() -> Result<crate::block::List<u8>, IoError> {
    crate::rt::io::stdin_whole()
        .await
        .map(crate::block::List::from)
        .map_err(|e| IoError::of(e, STDIN))
}

/// Standard input, one line at a time.
///
/// Part III 17.1, and the first thing here that reads an unbounded input in
/// **constant memory**: nothing holds the whole stream, so a pipe that never
/// ends is a program that never grows.
///
/// The lines are **owned**, and 17.1 says why: a file's line can be a view
/// because the file is still there to point at, and a stream's bytes are gone
/// once consumed. Keeping them would be `read_to_string` with extra steps.
/// That is also what keeps this expressible at all - an iterator may hand out
/// views into a buffer it does not own, and never into one it does
/// ([ADR-loop-failure-v2](../../../docs/specification/adr/adr-loop-failure-v2.md), Wall B).
///
/// **A step can fail**, and the item says so rather than pretending a failed
/// read is the end of the stream - which would turn a truncated input into a
/// shorter one, silently, and is the bug class Part I 6.4 refuses by name. What
/// a Nikaia program writes has none of that in it:
///
/// ```nika
/// fn count() -> i64 throws {
///     let mut n = 0
///     for line in io::lines() { n += 1 }
///     return n
/// }
/// ```
///
/// The failure travels out of the loop and out of the function, and the
/// compiler is what made `throws` be there (`NK2701`). `std.contracts` records
/// `iterates = "throws"` on `Lines`, which is how a compiler that cannot see
/// this body knows.
///
/// The trailing newline is not part of a line, and a final line without one is
/// still a line.
///
/// **This one does not suspend**, and the module comment says why: a step is an
/// `Iterator::next`, and a suspension point inside one needs a `for` over a
/// stream that neither this language nor the one below has decided.
/// [`read_to_string`] is the entry that does, for an input a program is willing
/// to hold whole.
///
/// **`numbered: false` counts no line** ([ADR-not-text-v1](../../../docs/specification/adr/adr-not-text-v1.md)
/// D4): the lines of standard input are counted a buffer at a time, when the
/// next read drops what was handed out, so that a line that is not text says
/// its line; a program that does not want that pays nothing for it, and its
/// `NotText`'s `line` is `None` from then on, for [`read_line`] too, since
/// lines not counted cannot be counted again.
pub async fn lines(numbered: bool) -> Lines {
    if !numbered {
        with_held(|held| held.lines = None);
    }
    Lines {
        _shared: (),
        pool: None,
    }
}

/// One line of standard input, without its line ending; `null` at the end of
/// the input (Part III 17.1).
///
/// **It reads from the buffer [`lines`] reads from**, so the two can be mixed:
/// a header read with this and a body read with [`read_exact`] leave the next
/// line where `lines()` finds it. A final line without a newline is still a
/// line, as in `lines()`.
///
/// It pauses while the stream has nothing to give, and fails where the line is
/// not UTF-8 or the input cannot be read.
pub async fn read_line() -> Result<Option<crate::block::Text>, IoError> {
    loop {
        if let Some(line) = with_held(Held::take_a_line) {
            return line.map(Some);
        }
        if with_held(|held| held.ended) {
            return Ok(None);
        }
        refill().await?;
    }
}

/// Exactly `n` bytes of standard input (Part III 17.1).
///
/// The framing of a protocol that says how long its body is - a
/// `Content-Length` header - needs exactly this: the body ends without a
/// newline, so no line reader can find its end. It reads from the buffer
/// [`lines`] and [`read_line`] read from.
///
/// **A short read is an error, not a shorter result** (Part I 6.4): an input
/// that ends before `n` bytes have come is `IoError`, and what did come is
/// not handed out as if it were the whole.
pub async fn read_exact(n: i64) -> Result<crate::bytes::Bytes, IoError> {
    let want = usize::try_from(n).map_err(|_| {
        IoError::of(
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                format!("read_exact of {n} bytes"),
            ),
            STDIN,
        )
    })?;
    loop {
        if let Some(bytes) = with_held(|held| held.take_exact(want)) {
            return Ok(bytes.into());
        }
        if with_held(|held| held.ended) {
            return Err(IoError::of(
                std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    format!("the input ended before {want} bytes"),
                ),
                STDIN,
            ));
        }
        refill().await?;
    }
}

/// Standard input, one line at a time, **as bytes** (Part III 17.1,
/// [ADR-not-text-v1](../../../docs/specification/adr/adr-not-text-v1.md)
/// Option D): every line is handed out, text or not, without its `\n`, and a
/// final line without a newline is still a line.
///
/// **It reads from the buffer [`lines`], [`read_line`] and [`read_exact`]
/// read from**, so all four can be mixed, and it counts the lines it hands
/// out in their count: a later `NotText` still says its line. Its lines are
/// owned, for the reason [`lines`]'s are. A step fails only where the input
/// cannot be read, never on encoding.
///
/// Where a line ends is decided in Nikaia
/// (`runtime/byte_lines.nika`); [`Held::take_bytes_line`] is the one
/// primitive that takes it out of the buffer (ADR-platform-layer-v1 D2).
pub async fn byte_lines() -> ByteLines {
    ByteLines { _shared: () }
}

/// `io::bytes()`, standard input in chunks as they arrive, and the
/// `ByteStream` it hands back: written in Nikaia over [`Stream::stdin`],
/// `runtime/bytes.nika` (#3457, Part III 17.1).
pub use crate::runtime::{Buffering, ByteStream, Stdout, bytes, stdout};

/// What [`byte_lines`] hands back: a handle a `for` walks, its step
/// `next().await`, as [`Lines`]'s is. The buffer is the process's ([`HELD`]).
pub struct ByteLines {
    _shared: (),
}

impl ByteLines {
    /// **The next line, as bytes**, pausing while the stream has nothing to
    /// give; `None` at the end of the input. It fails only where the input
    /// cannot be read.
    pub async fn next(&mut self) -> Option<Result<crate::bytes::Bytes, IoError>> {
        loop {
            if let Some(line) = with_held(Held::take_bytes_line) {
                return Some(Ok(line.into()));
            }
            if with_held(|held| held.ended) {
                return None;
            }
            if let Err(e) = refill().await {
                return Some(Err(e));
            }
        }
    }

    /// Every line, as a list — `Seq::collect`; the first failure ends it.
    pub async fn collect(mut self) -> Result<crate::block::List<crate::bytes::Bytes>, IoError> {
        let mut out = crate::block::List::new();
        while let Some(line) = self.next().await {
            out.push(line?);
        }
        Ok(out)
    }

    /// The line at a position, or nothing where the stream is shorter than
    /// that — `Seq::nth`.
    pub async fn nth(mut self, at: i64) -> Result<Option<crate::bytes::Bytes>, IoError> {
        if at < 0 {
            return Ok(None);
        }
        let mut seen = 0_i64;
        while let Some(line) = self.next().await {
            let line = line?;
            if seen == at {
                return Ok(Some(line));
            }
            seen += 1;
        }
        Ok(None)
    }
}

/// **The one buffer of standard input** a process has: what the last chunks
/// brought and what has not been handed out yet. [`lines`], [`read_line`],
/// [`read_exact`] and [`byte_lines`] all take from it, which is what lets
/// them be mixed (#1347).
static HELD: std::sync::Mutex<Held> = std::sync::Mutex::new(Held {
    held: Vec::new(),
    at: 0,
    ended: false,
    newlines: Newlines::NONE,
    start: 0,
    lines: Some(0),
});

/// `step` on the process's buffer. The lock is never held across an `await`.
fn with_held<T>(step: impl FnOnce(&mut Held) -> T) -> T {
    let mut held = HELD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    step(&mut held)
}

/// One more chunk of standard input into the buffer, or its end.
///
/// **Standard output is flushed first**, as C's stdio does before it reads a
/// line-buffered input: what a program wrote before it waits for an answer -
/// a prompt without its newline, a framed response whose body ends without one
/// (#1347) - reaches the other side before the program waits for it.
async fn refill() -> Result<(), IoError> {
    out_point();
    match crate::rt::io::stdin_chunk(CHUNK).await {
        Err(e) => {
            // The stream is over either way: a reader that kept asking
            // after a failure would loop on it.
            with_held(|held| held.ended = true);
            Err(IoError::of(e, STDIN))
        }
        Ok(chunk) => {
            with_held(|held| held.append(&chunk));
            Ok(())
        }
    }
}

/// What [`lines`] hands back.
///
/// A named type rather than `impl Iterator`, because the ledger names types and
/// a caller's compiler looks this one up by name (ADR-020).
///
/// **Its step pauses** ([ADR-172](../../../docs/specification/adr/adr-172.md)
/// D4), and the buffer is why that costs nothing: a hop to an I/O worker and
/// back is a wake-up, and paying one per *line* would make this slower than
/// the blocking reader it replaces. So a chunk comes back at a time and the
/// line endings are found here — one hop per buffer, and a program that reads
/// a million lines pays as many hops as it has buffers.
///
/// **Not an `Iterator`**, and that is the decision rather than an omission.
/// `Iterator::next` has no `await` in it, which is the whole reason D1 exists;
/// the inherent `async fn next` below is the shape a `for` over a pausing
/// sequence lowers to: its item is the line or the failure. A chain over the
/// lines, a `zip` included, is the loop or the state the compiler writes
/// (ADR-chain-loop-v2 D6, D7, #2927), no step here.
///
/// **`K` is how the pool counts the views of its buffers**
/// (ADR-stream-buffers-v1 D5): an atomic count per buffer (`Arc`, the
/// default, [`Lines::in_pool`]) or one cursor for views that come free in the
/// order they were made ([`tether::Cursor`](crate::tether::Cursor),
/// [`Lines::in_ring`]), as the compiler proved.
pub struct Lines<K: crate::tether::Pooled = std::sync::Arc<crate::tether::Keep>> {
    /// The buffer is the process's ([`HELD`]), shared with [`read_line`] and
    /// [`read_exact`]; a `Lines` is only the handle a `for` walks.
    _shared: (),
    /// **The pool a `for` over the lines reads into** ([`Lines::in_pool`]),
    /// where its lines are views; none where the lines are walked as values.
    pool: Option<Pool<K>>,
}

/// **A fixed pool of stream buffers** (ADR-stream-buffers-v1 D1, D3, D5): at
/// most `size` chunks of standard input, each in a keep of its own, which the
/// lines of a `for` view. A chunk no line is held in any more (its keep's
/// count is down to the pool's own) is the next read's buffer, so a loop in
/// its steady state allocates nothing, per chunk or per line.
struct Pool<K: crate::tether::Pooled> {
    /// The size the compiler counted: the names that hold a line across turns,
    /// the chunk being read and the one a cut line moves into (D3).
    size: usize,
    chunks: Vec<Chunk<K>>,
    /// What the keeps are counted with beside them: nothing, or the ring
    /// whose cursor says which buffers are free (D5's second step). Declared
    /// after `chunks`, so the ring is closed once its cursors are gone.
    counts: K::Pool,
    /// The chunk the lines are cut from now.
    current: usize,
    /// How far into it the lines already handed out reach.
    at: usize,
    /// The newlines of the current chunk found ahead of `at`.
    newlines: Newlines,
    /// **How far past a line's start a check as UTF-8 reaches**: the line
    /// alone the first time, twice as far with each check after. A loop that
    /// stops early has checked little more than its lines, and one that reads
    /// on checks each chunk about once.
    reach: usize,
    /// **The current chunk's checked stretch**, as its last check recorded
    /// it: a line inside it needs no look at the chunk to know it is text.
    /// [`UNCHECKED`] before the chunk's first check, and after a read, which
    /// forgets the chunk's stretch.
    checked: std::ops::Range<usize>,
    /// The stream is over: what is left after `at` is the last line.
    ended: bool,
    /// More chunks are held than the compiler counted, under `nikaia test`:
    /// the next line stops the run at its loop (D9, ADR-tether-v1 D15).
    over: bool,
    /// The reply channel of every read of this loop, kept so a read allocates
    /// none.
    reply: std::sync::mpsc::SyncSender<(Vec<u8>, std::io::Result<usize>)>,
    answer: std::sync::mpsc::Receiver<(Vec<u8>, std::io::Result<usize>)>,
    /// Where the current chunk starts in the input, a byte offset
    /// (ADR-not-text-v1 D3): one add a read.
    start: u64,
    /// The lines that ended before the current chunk starts, counted when a
    /// read drops them; `None` where the program asked for none (D4).
    lines: Option<i64>,
}

/// A checked stretch no line lies in, not even an empty one: nothing of the
/// chunk is checked yet.
const UNCHECKED: std::ops::Range<usize> = usize::MAX..usize::MAX;

/// One buffer of a [`Pool`]: its keep, which the lines' holders count, and
/// its bytes, shared with that keep while the keep holds them, with the
/// stretch of them checked as UTF-8 (a stretch at a time, not line by line).
struct Chunk<K> {
    keep: K,
    bytes: checked_text::CheckedRun<ChunkBytes>,
    place: crate::tether::Place,
}

/// A chunk's bytes as the keep holds them: the other handle on them is the
/// pool's, which changes them only once this one is dropped
/// ([`std::sync::Arc::get_mut`]), so they stay where they are while a view of
/// them lives.
#[derive(Clone)]
struct ChunkBytes(std::sync::Arc<Vec<u8>>);

impl AsRef<[u8]> for ChunkBytes {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

impl crate::tether::Viewed for ChunkBytes {
    fn bytes(&self) -> &[u8] {
        &self.0
    }
}

/// **One line of a `for` over [`Lines::in_pool`]**: a view of the chunk it was
/// cut from, the keep that chunk lives in and its place there, which a name
/// that holds the line across turns takes a count on
/// (`tether::Held::in_place`, ADR-stream-buffers-v1 D2).
pub struct Line<'a, K = std::sync::Arc<crate::tether::Keep>> {
    text: &'a str,
    keep: &'a K,
    place: crate::tether::Place,
    /// The pool ran over under `nikaia test` (D9).
    over: Option<usize>,
}

impl<'a, K> Line<'a, K> {
    /// The text, its keep and its place, as the loop binds them.
    ///
    /// **More buffers held than the compiler counted is the compiler's
    /// fault** (ADR-stream-buffers-v1 D3, D9; ADR-tether-v1 D15): a program
    /// takes one more buffer and goes on, and a run under `nikaia test`
    /// panics here, at the loop's line.
    #[track_caller]
    #[inline]
    pub fn parts(self) -> (&'a str, &'a K, crate::tether::Place) {
        if let Some(size) = self.over {
            over_the_pool(size);
        }
        (self.text, self.keep, self.place)
    }
}

/// More chunks of a stream held at once than the pool the compiler counted.
#[track_caller]
#[cold]
fn over_the_pool(size: usize) -> ! {
    panic!(
        "a loop over a stream holds more than the {size} buffers the compiler counted for it (ADR-stream-buffers-v1 D3, D9). This is a bug in Nikaia, not in your program: the compiler's fault in counting where its lines are kept. Please report it, with this message, at https://github.com/Nikaia-Foundation/Nikaia/issues."
    )
}

/// Whether this run is one of `nikaia test`'s, which names a directory for
/// every test it runs (ADR-247 D5). Read once.
fn under_test() -> bool {
    static UNDER_TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *UNDER_TEST.get_or_init(|| std::env::var_os(crate::fs::TEST_DIR_VAR).is_some())
}

/// What standard input has brought and not yet handed out.
struct Held {
    /// What the last chunks brought and what has not been handed out yet.
    held: Vec<u8>,
    /// How far into `held` the lines already handed out reach.
    at: usize,
    /// The stream is over: no further chunk is asked for, and what is left in
    /// `held` is the last line if it is not empty.
    ended: bool,
    /// The newlines of `held` found ahead of `at`; forgotten wherever `held`
    /// changes.
    newlines: Newlines,
    /// Where `held` starts in the input, a byte offset (ADR-not-text-v1 D3).
    start: u64,
    /// The lines that ended before `held` starts, `None` once a program asked
    /// for none to be counted (D4).
    lines: Option<i64>,
}

/// **The newlines of a buffer, found a block of 64 bytes at a time**
/// ([ADR-375](../../../docs/specification/adr/adr-375.md) D1's masks, one
/// bit a byte, at the build's vector width): one compare finds the ends of
/// every line in its block, and each line after the first takes a bit off the
/// mask instead of a search of its own. **A long line goes to `memchr`**
/// (ADR-320 D6), which reads at its full width without a mask a block: a line
/// that has not ended after [`Newlines::LONG`] bytes of masks is looked for
/// with it, and so is the line after a long one, until a line is short again.
/// So a buffer of long lines costs one search a line, and one of short lines a
/// compare a block and a few instructions a line.
///
/// It holds positions in one buffer: whoever changes the bytes or moves back
/// in them [`forget`](Newlines::forget)s first, or says how far the bytes
/// are known to hold no newline ([`none_before`](Newlines::none_before)), so
/// that the rest of a line a read cut short is not searched again after the
/// next read. Moving forward needs nothing, since a newline before the place
/// asked from is passed over.
struct Newlines {
    /// The end of the bytes looked at. Every newline before it and not yet
    /// handed out is a bit of `bits`, bit `i` the byte at `upto - 64 + i`;
    /// none lies before that block.
    upto: usize,
    bits: u64,
    /// The last line found was [`Newlines::LONG`] bytes long or longer.
    long: bool,
}

impl Newlines {
    /// Nothing looked at yet.
    const NONE: Newlines = Newlines {
        upto: 0,
        bits: 0,
        long: false,
    };

    /// **How long a line is read in masks before `memchr` takes over**: two
    /// blocks. Below that a mask costs less than a search (each about 20
    /// instructions, against about 50 for a call of `memchr`), above it
    /// `memchr`'s wider reads cost less.
    const LONG: usize = 2 * crate::byteset::BLOCK;

    /// The bytes changed, or the place moves back: look again. Whether the
    /// last line was long is kept, as the guess for the next.
    fn forget(&mut self) {
        self.none_before(0);
    }

    /// The bytes changed, and the first `at` of them hold no newline.
    fn none_before(&mut self, at: usize) {
        self.upto = at;
        self.bits = 0;
    }

    /// **The first newline at or after `from`** in `bytes`, or `None` where
    /// they hold none from there.
    #[inline]
    fn find(&mut self, bytes: &[u8], from: usize) -> Option<usize> {
        use crate::byteset::Blocks;
        const BLOCK: usize = crate::byteset::BLOCK;
        let mut start = from;
        if from < self.upto {
            // The bytes up to `upto` were looked at, and what is left of
            // their newlines is `bits`, those before `from` passed over.
            self.bits &= u64::MAX << (from + BLOCK).saturating_sub(self.upto);
            if self.bits != 0 {
                let at = self.upto - BLOCK + self.bits.trailing_zeros() as usize;
                self.bits &= self.bits - 1;
                self.long = false;
                return Some(at);
            }
            start = self.upto;
        } else {
            self.bits = 0;
        }
        if !self.long {
            while start - from < Newlines::LONG {
                let Some(block) = bytes.get(start..start + BLOCK) else {
                    break;
                };
                let bits = crate::byteset::Few(*b"\n").mask(block.try_into().expect("a block"));
                self.upto = start + BLOCK;
                if bits != 0 {
                    let at = start + bits.trailing_zeros() as usize;
                    self.bits = bits & (bits - 1);
                    self.long = at - from >= Newlines::LONG;
                    return Some(at);
                }
                start = self.upto;
            }
        }
        // `memchr` from `start`: no newline lies between `from` and it.
        match memchr::memchr(b'\n', bytes.get(start..).unwrap_or_default()) {
            Some(found) => {
                let at = start + found;
                self.upto = at + 1;
                self.long = at - from >= Newlines::LONG;
                Some(at)
            }
            None => {
                self.upto = start.max(bytes.len());
                None
            }
        }
    }
}

/// How much of standard input one hop to a worker asks for.
///
/// **A pipe's capacity on Linux**, so that one read can take everything a full
/// pipe holds (#423). It was `BufReader`'s 8 KiB, and on a pipe that is already
/// full - `cat file | prog` - the hops were the cost: 4 M lines (60 MB) took
/// 791 ms at 8 KiB and 414 ms at 64 KiB, best of 9, and 671 against 389 ms
/// read from a file redirected to standard input. It is still **one read** a
/// hop, so a slow pipe hands over whatever is there, as before. Zeroing the
/// buffer before the read, measured on its own, cost nothing that showed.
const CHUNK: usize = 64 * 1024;

impl Lines {
    /// **The lines read into a pool of `size` buffers and handed out as
    /// views** (ADR-stream-buffers-v1 D1, D3): what a `for` over the lines is
    /// lowered to, `size` the count `--tethers` names for the loop. What
    /// standard input has brought and not handed out yet is the first
    /// buffer's start, and what the loop leaves unread goes back there when
    /// it ends, so [`read_line`] after it finds the next line.
    pub fn in_pool(self, size: i64) -> Lines {
        self.pooled(size)
    }

    /// **[`Lines::in_pool`], its buffers counted with one cursor**
    /// (ADR-stream-buffers-v1 D5's second step): where the compiler proved
    /// that the lines held past their turn come free in the order they were
    /// read - a fixed number of names that shift, one task receiving them in
    /// order - a held line takes its place in that order
    /// ([`tether::Cursor::hold`](crate::tether::Cursor::hold)) instead of a
    /// count on its buffer.
    pub fn in_ring(self, size: i64) -> Lines<crate::tether::Cursor> {
        self.pooled(size)
    }

    /// **[`Lines::in_pool`], its buffers counted plainly**
    /// (ADR-stream-buffers-v1 D5's third step): where the compiler proved
    /// that the lines held past their turn stay on the thread that reads
    /// them, a held line takes a plain count on its buffer.
    pub fn in_pool_plain(self, size: i64) -> Lines<std::rc::Rc<crate::tether::Keep>> {
        self.pooled(size)
    }

    /// The lines read into a pool whose keeps are `K`.
    fn pooled<K: crate::tether::Pooled>(self, size: i64) -> Lines<K> {
        let size = usize::try_from(size).unwrap_or(2).max(2);
        let (held, ended, start, lines) = with_held(|held| {
            let start = held.start + held.at as u64;
            let lines = held.lines.map(|n| n + newlines_in(&held.held[..held.at]));
            let rest = held.held.split_off(held.at);
            held.held.clear();
            held.at = 0;
            held.start = start;
            held.lines = lines;
            held.newlines.forget();
            (rest, held.ended, start, lines)
        });
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        let mut pool = Pool {
            size,
            chunks: Vec::with_capacity(size),
            counts: K::pool(size),
            current: 0,
            at: 0,
            newlines: Newlines::NONE,
            reach: 0,
            checked: UNCHECKED,
            ended,
            over: false,
            reply,
            answer,
            start,
            lines,
        };
        let mut first = Pool::<K>::buffer();
        first.extend_from_slice(&held);
        let chunk = pool.chunk(first);
        pool.chunks.push(chunk);
        Lines {
            _shared: (),
            pool: Some(pool),
        }
    }
}

impl<K: crate::tether::Pooled> Lines<K> {
    /// **The next line of the pool, as a view** of the chunk it was cut from
    /// ([`Lines::in_pool`]), pausing while the stream has nothing to give.
    /// A line that is not UTF-8 is the step's [`IoError`], as in
    /// [`Lines::next`]; the line endings are the same.
    pub async fn next_line(&mut self) -> Option<Result<Line<'_, K>, IoError>> {
        let pool = self.pool.as_mut()?;
        let (from, to) = loop {
            if let Some(found) = pool.cut() {
                break found;
            }
            if pool.ended {
                return None;
            }
            if let Err(e) = pool.refill().await {
                return Some(Err(e));
            }
        };
        // Written only where the pool ran over, which is never in a run
        // the compiler counted right.
        let over = if pool.over {
            pool.over = false;
            Some(pool.size)
        } else {
            None
        };
        // **The chunk is checked as UTF-8 a stretch at a time**, from the
        // first line that reaches past the checked stretch and as far as
        // `reach` says, and each line is cut from that stretch without a check
        // of its own. The stretch stops short of a character the read cut in
        // two, whose line is unfinished and moves into the next read, and of a
        // byte that is not text, whose line is the step's failure, as the
        // check of that line alone was; the line after it checks again from
        // its own start.
        if from < pool.checked.start || to > pool.checked.end {
            pool.check(from, to);
        }
        let chunk = &pool.chunks[pool.current];
        match chunk.bytes.text(from..to) {
            Some(text) => Some(Ok(Line {
                text,
                keep: &chunk.keep,
                place: chunk.place,
                over,
            })),
            // `cut` has already moved past this line and its newline, so the
            // next step reads the line after it, as in [`Lines::next`].
            None => Some(Err(BadText::in_stream(
                chunk.bytes.bytes(),
                from,
                to,
                pool.start,
                pool.lines,
            ))),
        }
    }

    /// The next line, **pausing** while the stream has nothing to give
    /// ([ADR-172](../../../docs/specification/adr/adr-172.md) D4).
    ///
    /// **`IoError` and not the language below's own**
    /// ([ADR-280](../../../docs/specification/adr/adr-280.md) D5): a step of
    /// this fails, so the function around the `for` says `throws` — and what it
    /// throws is what `std` says it throws, here as everywhere else. This was
    /// the one surface that record missed, and it showed the day a program
    /// whose whole set was `io::IoError` got a **named** channel
    /// ([ADR-280](../../../docs/specification/adr/adr-280.md) D9): the `?` the
    /// loop's step takes had a raw `std::io::Error` on the left of it and a
    /// named one on the right.
    ///
    /// The trailing newline is not part of a line, a `\r` before it is not
    /// either, and a final line without one is still a line — which is
    /// `BufRead::lines`' own rule, kept because programs were written against
    /// it.
    ///
    /// **A line that is not UTF-8 is consumed before its `NotText` is
    /// returned** (Part III 17.1): the step that fails has already passed the
    /// line and its newline, so a program that catches the failure and asks
    /// for lines again reads on from the next one. That is sound because a
    /// `\n` byte never occurs inside a UTF-8 character, so the newline after
    /// a bad byte is always a character boundary.
    pub async fn next(&mut self) -> Option<Result<crate::block::Text, IoError>> {
        loop {
            if let Some(line) = with_held(Held::take_a_line) {
                return Some(line);
            }
            if with_held(|held| held.ended) {
                return None;
            }
            if let Err(e) = refill().await {
                return Some(Err(e));
            }
        }
    }

    /// Everything the sequence produces, as a list — `Seq::collect` over a
    /// sequence whose step pauses
    /// ([ADR-172](../../../docs/specification/adr/adr-172.md) D5).
    ///
    /// **The eager walks**: what `collect` and `nth` hand back is a value of
    /// its own, so each is a loop around [`Lines::next`] and nothing more.
    /// A chain over the lines, and its `count`, `join`, `fold`, `any` and
    /// `all`, is the loop or the state the compiler writes over
    /// [`Lines::next_line`] (ADR-chain-loop-v2 D6, D7), no step here.
    ///
    /// **The first failure ends the walk.** A `collect` that swallowed one
    /// would turn a truncated stream into a shorter list, which is the bug
    /// class Part I 6.4 refuses by name — and is what this entry did until
    /// D5, when `Lines` was an `Iterator` over `Result` and the ledger said
    /// the result was a list of strings.
    pub async fn collect(mut self) -> Result<crate::block::List<crate::block::Text>, IoError> {
        let mut out = crate::block::List::new();
        while let Some(line) = self.next().await {
            out.push(line?);
        }
        Ok(out)
    }

    /// The line at a position, or nothing where the stream is shorter than that
    /// — `Seq::nth`. It walks up to that position to answer.
    pub async fn nth(mut self, at: i64) -> Result<Option<crate::block::Text>, IoError> {
        if at < 0 {
            return Ok(None);
        }
        let mut seen = 0_i64;
        while let Some(line) = self.next().await {
            let line = line?;
            if seen == at {
                return Ok(Some(line));
            }
            seen += 1;
        }
        Ok(None)
    }
}

impl Held {
    /// A chunk appended, or the end where it is empty.
    ///
    /// What has been handed out is dropped before the new bytes go in, so the
    /// buffer is the size of what is *unread* rather than of everything the
    /// stream ever carried - which is what keeps a pipe larger than memory a
    /// program that does not grow (Part III, 17.1).
    fn append(&mut self, chunk: &[u8]) {
        if chunk.is_empty() {
            self.ended = true;
            return;
        }
        // What is dropped is counted first, once a buffer, never a line
        // (ADR-not-text-v1 D3, D4).
        self.start += self.at as u64;
        if let Some(lines) = &mut self.lines {
            *lines += newlines_in(&self.held[..self.at]);
        }
        self.held.drain(..self.at);
        self.at = 0;
        self.held.extend_from_slice(chunk);
        self.newlines.forget();
    }

    /// **The next line's bytes out of what is held**, where
    /// `runtime/byte_lines.nika` says a line has ended: the one primitive of
    /// [`byte_lines`] (ADR-platform-layer-v1 D2). The reader moves past the
    /// line and its `\n`, which [`Held::append`] counts when it drops them.
    fn take_bytes_line(&mut self) -> Option<Vec<u8>> {
        let rest = &self.held[self.at..];
        let (len, step) = crate::runtime::byte_lines::byte_line_cut(rest, self.ended)?;
        let line = rest[..len as usize].to_vec();
        self.at += step as usize;
        Some(line)
    }

    /// The next `want` bytes, where that many are held.
    fn take_exact(&mut self, want: usize) -> Option<Vec<u8>> {
        let rest = &self.held[self.at..];
        if rest.len() < want {
            return None;
        }
        let bytes = rest[..want].to_vec();
        self.at += want;
        Some(bytes)
    }

    /// One line out of what is already held, where there is one.
    ///
    /// A whole line is one with its newline in hand; at the end of the stream
    /// the remainder is a line too, and `None` there means there is nothing
    /// left at all.
    fn take_a_line(&mut self) -> Option<Result<crate::block::Text, IoError>> {
        let rest = &self.held[self.at..];
        // The newlines found a block at a time, never a loop over the bytes.
        let (line, step) = match self.newlines.find(&self.held, self.at) {
            Some(end) => (&rest[..end - self.at], end - self.at + 1),
            None if self.ended && !rest.is_empty() => (rest, rest.len()),
            None => return None,
        };
        let line = match line.strip_suffix(b"\r") {
            Some(shorter) => shorter,
            None => line,
        };
        let text = crate::block::Text::from_utf8(crate::block::List::from(line));
        let text = text.map_err(|_| {
            BadText::in_stream(
                &self.held,
                self.at,
                self.at + line.len(),
                self.start,
                self.lines,
            )
        });
        // Past the line whether it is text or not: a bad line is consumed
        // before its `NotText` goes out, so the next step starts at the next
        // line (Part III 17.1; `\n` is never inside a UTF-8 character).
        self.at += step;
        Some(text)
    }
}

impl<K: crate::tether::Pooled> Pool<K> {
    /// An empty buffer of a chunk's size and room for a cut line.
    fn buffer() -> Vec<u8> {
        Vec::with_capacity(CHUNK + CHUNK / 4)
    }

    /// `bytes` put into a keep of their own.
    fn chunk(&mut self, bytes: Vec<u8>) -> Chunk<K> {
        let bytes = ChunkBytes(std::sync::Arc::new(bytes));
        let keep = K::fresh(&mut self.counts);
        let (_, place) = keep.put_viewed_at(bytes.clone());
        Chunk {
            keep,
            bytes: checked_text::CheckedRun::new(bytes),
            place,
        }
    }

    /// **Check the current chunk as UTF-8** from the line `from..to` on, as
    /// far as `reach` says, and reach twice as far the next time.
    #[cold]
    fn check(&mut self, from: usize, to: usize) {
        let reach = (to - from).max(self.reach);
        let bytes = &mut self.chunks[self.current].bytes;
        bytes.check(from..from.saturating_add(reach));
        self.checked = bytes.checked().unwrap_or(UNCHECKED);
        self.reach = reach.max(1).saturating_mul(2);
    }

    /// The next whole line of the current chunk, as the range of its bytes
    /// without the line ending, where it holds one; at the end of the stream
    /// the rest is a line too.
    fn cut(&mut self) -> Option<(usize, usize)> {
        let bytes = self.chunks[self.current].bytes.bytes();
        // The newlines found a block at a time, never a loop over the bytes.
        let (len, step) = match self.newlines.find(bytes, self.at) {
            Some(end) => (end - self.at, end - self.at + 1),
            None if self.ended && self.at < bytes.len() => {
                (bytes.len() - self.at, bytes.len() - self.at)
            }
            None => return None,
        };
        let from = self.at;
        let mut to = from + len;
        if to > from && bytes[to - 1] == b'\r' {
            to -= 1;
        }
        self.at += step;
        Some((from, to))
    }

    /// **The buffer the next read goes into**: the current chunk where no
    /// line is held in it any more, else another such, else a new one while
    /// the pool is not full. More than that is the compiler's fault (D9): one
    /// more buffer, and under `nikaia test` the next line says so.
    fn free(&mut self) -> usize {
        let counts = &self.counts;
        let unheld = |chunk: &Chunk<K>| chunk.keep.unheld(counts);
        if unheld(&self.chunks[self.current]) {
            return self.current;
        }
        if let Some(at) = self.chunks.iter().position(unheld) {
            return at;
        }
        if self.chunks.len() >= self.size && under_test() {
            self.over = true;
        }
        let chunk = self.chunk(Pool::<K>::buffer());
        self.chunks.push(chunk);
        self.chunks.len() - 1
    }

    /// **One more read of standard input**, into a free buffer whose start is
    /// the line the current chunk ends in unfinished (D8): standard output
    /// flushed first, as [`refill`] does. Asked for where the cut found no
    /// newline after `at`, so that line is not searched again.
    async fn refill(&mut self) -> Result<(), IoError> {
        // The read changes the bytes, and the chunk forgets its stretch.
        self.checked = UNCHECKED;
        // What the read drops is counted now, once a buffer and never a line
        // (ADR-not-text-v1 D3, D4), and kept once the read is in.
        let dropped = self.at;
        let ended_lines = match self.lines {
            Some(_) => newlines_in(&self.chunks[self.current].bytes.bytes()[..dropped]),
            None => 0,
        };
        out_point();
        let into = self.free();
        let mut bytes = {
            let (current, chunk) = if into == self.current {
                (None, &mut self.chunks[into])
            } else if into < self.current {
                let (low, high) = self.chunks.split_at_mut(self.current);
                (Some(&high[0]), &mut low[into])
            } else {
                let (low, high) = self.chunks.split_at_mut(into);
                (Some(&low[self.current]), &mut high[0])
            };
            if let Some(keep) = chunk.keep.renew(&self.counts) {
                *keep = crate::tether::Keep::new();
            }
            let mut bytes = std::mem::take(
                std::sync::Arc::get_mut(&mut chunk.bytes.get_mut().0)
                    .expect("a free chunk's bytes are the pool's alone"),
            );
            match current {
                None => {
                    bytes.drain(..self.at);
                }
                Some(current) => {
                    bytes.clear();
                    bytes.extend_from_slice(&current.bytes.bytes()[self.at..]);
                }
            }
            bytes
        };
        // What moved to the buffer's start is the rest of a line whose
        // newline the cut did not find.
        let unfinished = bytes.len();
        let (back, read) =
            crate::rt::io::stdin_into(std::mem::take(&mut bytes), CHUNK, &self.reply, &self.answer)
                .await;
        let read = match read {
            Ok(read) => read,
            Err(e) => {
                // The stream is over either way: a reader that kept asking
                // after a failure would loop on it.
                self.ended = true;
                return Err(IoError::of(e, STDIN));
            }
        };
        if read == 0 {
            self.ended = true;
        }
        let chunk = &mut self.chunks[into];
        *std::sync::Arc::get_mut(&mut chunk.bytes.get_mut().0)
            .expect("a free chunk's bytes are the pool's alone") = back;
        let keep = chunk
            .keep
            .renew(&self.counts)
            .expect("a free chunk's keep is the pool's alone");
        let (_, place) = keep.put_viewed_at(chunk.bytes.get_ref().clone());
        chunk.place = place;
        self.current = into;
        self.at = 0;
        self.start += dropped as u64;
        if let Some(lines) = &mut self.lines {
            *lines += ended_lines;
        }
        self.newlines.none_before(unfinished);
        Ok(())
    }
}

impl<K: crate::tether::Pooled> Drop for Lines<K> {
    /// **What the loop left unread goes back to standard input's buffer**, so
    /// that a [`read_line`] or a second `io::lines()` after it starts where
    /// this one stopped.
    fn drop(&mut self) {
        let Some(pool) = self.pool.take() else {
            return;
        };
        let chunk = pool.chunks[pool.current].bytes.bytes();
        let rest = &chunk[pool.at..];
        let ended = pool.ended;
        let start = pool.start + pool.at as u64;
        let lines = pool.lines.map(|n| n + newlines_in(&chunk[..pool.at]));
        with_held(|held| {
            held.start = start;
            held.lines = lines;
            let mut back = rest.to_vec();
            back.extend_from_slice(&held.held[held.at..]);
            held.held = back;
            held.at = 0;
            held.newlines.forget();
            held.ended = held.ended || ended;
        });
    }
}

/// **A byte stream** (ADR-stream-buffers-v1 D1, #2853): input read in order
/// and not held whole - standard input ([`Stream::stdin`]) or a file opened
/// as a stream ([`Stream::file`]). A program reads it a buffer at a time
/// with [`Stream::read`], or hands it to a `@stream` grammar entry, which
/// reads it into the pool of its walk (ADR-grammar-typed-read-v2 D7).
///
/// It is one platform read (`std::io::Read`) and its error mapping, with no
/// decision in it (ADR-platform-layer-v1): what is read, and how much is
/// held, is the program's and the compiler's.
pub struct Stream {
    source: Box<dyn std::io::Read + Send>,
    shown: String,
}

/// What a struct that holds a [`Stream`] prints for `Debug`: what it reads.
impl std::fmt::Debug for Stream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "io::Stream({})", self.shown)
    }
}

/// **Standard input as a stream**: what the shared buffer of [`lines`],
/// [`read_line`] and [`read_exact`] still holds comes first, so a header
/// read with those leaves the rest where the stream starts.
struct StdinSource;

impl std::io::Read for StdinSource {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        if into.is_empty() {
            return Ok(0);
        }
        let held = with_held(|held| {
            let rest = &held.held[held.at..];
            let n = rest.len().min(into.len());
            into[..n].copy_from_slice(&rest[..n]);
            held.at += n;
            (n, held.ended)
        });
        match held {
            (0, true) => Ok(0),
            (0, false) => {
                out_point();
                std::io::stdin().read(into)
            }
            (n, _) => Ok(n),
        }
    }
}

impl Stream {
    /// Standard input, read as a stream.
    pub fn stdin() -> Stream {
        Stream {
            source: Box::new(StdinSource),
            shown: STDIN.to_owned(),
        }
    }

    /// A file opened to be read as a stream, from its start.
    pub fn file(
        path: impl AsRef<std::path::Path>,
        root: &crate::fs::Root,
    ) -> Result<Stream, IoError> {
        let asked = path.as_ref();
        let file = crate::fs::open_to_read(asked, root)?;
        Ok(Stream {
            source: Box::new(file),
            shown: asked.display().to_string(),
        })
    }

    /// Bytes into `into`, the next the stream has; how many, `0` at its end.
    pub fn read(&mut self, into: &mut [u8]) -> Result<i64, IoError> {
        loop {
            match self.source.read(into) {
                Ok(n) => return Ok(i64::try_from(n).unwrap_or(i64::MAX)),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => return Err(IoError::of(e, &self.shown)),
            }
        }
    }
}

/// The platform read a `@stream` grammar entry reads a stream through
/// (ADR-grammar-typed-read-v2 D7).
impl std::io::Read for Stream {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        self.source.read(into)
    }
}
