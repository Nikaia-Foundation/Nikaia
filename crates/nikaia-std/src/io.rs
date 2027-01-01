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
    pub what: crate::block::Text,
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
    pub fn in_whole(
        what: impl Into<crate::block::Text>,
        input: &crate::bytes::Bytes,
        at: usize,
    ) -> IoError {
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
    pub fn in_slice(what: impl Into<crate::block::Text>, input: &[u8], at: usize) -> IoError {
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
            what: STDIN.into(),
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
    hosted_prints();
    out_written::<true>(args)
}

/// [`println`] without the line end.
pub fn print(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    hosted_prints();
    out_written::<false>(args)
}

/// [`println`] to standard error, which is not buffered (D4): standard
/// output is emptied first, so the two keep the order they were written in
/// (D3.3).
pub fn eprintln(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    hosted_prints();
    out_point();
    written(err_sink(), args, true, STDERR)
}

/// [`print`] to standard error.
pub fn eprint(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    hosted_prints();
    out_point();
    written(err_sink(), args, false, STDERR)
}

const STDOUT: &str = "standard output";
const STDERR: &str = "standard error";

/// Standard error, as a writer: the process's, natively.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
fn err_sink() -> std::io::StderrLock<'static> {
    std::io::stderr().lock()
}

/// **Standard error on `wasm32-unknown`** (#4380): the host's, through
/// `env.nikaia_write` (`host-io`, ADR-platform-layer-v1). Rust's own
/// `stderr()` there drops every byte. One print is handed over whole, when
/// the writer is dropped at its end, so the host sees its text and line end
/// in one call.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn err_sink() -> HostErr {
    HostErr(Vec::new())
}

/// One print to standard error on `wasm32-unknown`, gathered and handed to
/// the host when dropped.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
struct HostErr(Vec<u8>);

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl std::io::Write for HostErr {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.0.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl Drop for HostErr {
    fn drop(&mut self) {
        host_write(host_io::STDERR, &self.0);
    }
}

/// **The host's write on `wasm32-unknown`** (#4380), set by the first print:
/// the buffer's points ([`out_point`], which every entry point's return
/// reaches) call it only through here, so a module that never prints does
/// not import `env.nikaia_write`.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
static HOST_WRITE: std::sync::OnceLock<fn(i32, &[u8])> = std::sync::OnceLock::new();

/// A print is linked in: the host's write is taken (`wasm32-unknown`).
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
#[inline]
fn hosted_prints() {
    HOST_WRITE.get_or_init(|| host_io::write);
}

/// Nothing to take off `wasm32-unknown`: the process writes itself.
#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
#[inline(always)]
fn hosted_prints() {}

/// `bytes` of `stream`, handed to the host where a print took its write;
/// nothing was printed otherwise.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn host_write(stream: i32, bytes: &[u8]) {
    if let Some(write) = HOST_WRITE.get()
        && !bytes.is_empty()
    {
        write(stream, bytes);
    }
}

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
///
/// The common case, standard output by block with room in the thread's
/// buffer, is inlined into the caller ([`out_put_fast`]); the rest is
/// [`print_bytes_full`].
#[inline]
pub fn print_bytes(bytes: &[u8], to_err: bool, newline: bool) -> Result<(), IoError> {
    hosted_prints();
    if !to_err && out_put_fast(bytes, newline) {
        return Ok(());
    }
    print_bytes_full(bytes, to_err, newline)
}

/// **Bytes copied into the thread's buffer where nothing else is to do**
/// (D5.1, D5.2): by block, the thread in no call, `whole` block, held unit or
/// kept failure, and room for the bytes and the line end. The call is then a
/// unit by itself, as in [`out_mine`]'s common end, and nothing is written;
/// otherwise `false`, and [`print_bytes_full`] takes the call. The buffer's
/// [`WINDOW`] is open exactly when its state was 0 at the last borrow's end
/// ([`OutBorrow`]), so the borrow flag and the state are not read here.
#[inline(always)]
fn out_put_fast(data: &[u8], newline: bool) -> bool {
    WINDOW.with(|window| window.put(data, newline, &MODE))
}

/// [`print_bytes`] off the common case: standard error, or standard output
/// through [`out_call`].
#[inline(never)]
fn print_bytes_full(bytes: &[u8], to_err: bool, newline: bool) -> Result<(), IoError> {
    match to_err {
        true => {
            use std::io::Write;
            out_point();
            let mut to = err_sink();
            let mut wrote = to.write_all(bytes);
            if newline && wrote.is_ok() {
                wrote = to.write_all(b"\n");
            }
            wrote.map_err(|error| print_error(error, STDERR))
        }
        false => match out_window_full(bytes, newline) {
            Some(wrote) => wrote,
            None => out_append(bytes, newline),
        },
    }
}

/// **A print the open [`WINDOW`] has no room for** (D5.1, D5.2): by block,
/// the buffer outside every call, so the call is a unit by itself. The
/// buffer's text and the bytes go out in one `writev`, the bytes not copied,
/// and the buffer is empty again; `None` where the window is closed or the
/// mode is not by block, for [`out_append`].
#[inline]
fn out_window_full(data: &[u8], newline: bool) -> Option<Result<(), IoError>> {
    if MODE.get() != BLOCK {
        return None;
    }
    WINDOW
        .try_with(|window| {
            if !window.is_open() {
                return None;
            }
            // Open, so this thread holds no unit ([`HOLDING`]): any id but
            // another thread's [`Mine::id`] waits for the holder's end, and
            // the window's own address is one, distinct from every `Mine`.
            let id = std::ptr::from_ref(window).addr();
            let end: &[u8] = if newline { b"\n" } else { b"" };
            let wrote = window.emptied(|text| fd(id).write([text, data, end]));
            Some(wrote.map_err(|error| print_error(error, STDOUT)))
        })
        .ok()
        .flatten()
}

/// A failed write's error: the stream's name and what the operating system
/// said, `standard output: Broken pipe (os error 32)`.
pub(crate) fn print_error(error: impl std::fmt::Display, what: &str) -> IoError {
    IoError::Other(format!("{what}: {error}"))
}

/// **Standard output's buffers**
/// ([ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)
/// D5): one per runtime thread, 64 KiB, which `print` and `println` format
/// straight into, with no staging copy, no lock and no atomic per call
/// (D5.1). Thread-held state of the process, so it is the runtime's and not
/// Nikaia's (ADR-281 D32: the language has no global mutable data); the API
/// over it, `io::stdout()` and `io::Buffering`, is Nikaia
/// (`runtime/stdout.nika`).
///
/// Every point empties its own thread's buffer only (D5.5): no registry, no
/// other thread ever reaches a buffer. The descriptor is under [`FD`], taken
/// only when a buffer is emptied.
struct Mine {
    buf: std::cell::RefCell<Buf>,
    /// Whether a print nested in the call in progress (a `Display` that
    /// prints, D5.1) staged text in [`Mine::staged`].
    nested: std::cell::Cell<bool>,
    /// The text of the prints nested in the call in progress, which the call
    /// puts before its own.
    staged: std::cell::RefCell<Vec<u8>>,
    /// The failure of the call that just ended, which the call throws
    /// ([`out_thrown`]): kept off the call's return value, so the common
    /// return is one byte.
    thrown: std::cell::Cell<Option<IoError>>,
}

/// **A buffer's memory, while the buffer borrows it** ([`OutBorrow`]): its
/// capacity is the room; the `Vec`'s length is what was ever initialized,
/// grown by what an append writes past it, or in steps of [`OUT_UNCOPIED`]
/// where a piece is written in place past it; `used`
/// is what was written and not yet emptied. Prints on the common way never
/// zero the room: [`WINDOW`] writes into the capacity.
struct Room {
    mem: Vec<u8>,
    used: usize,
}

impl Room {
    fn len(&self) -> usize {
        self.used
    }

    fn is_empty(&self) -> bool {
        self.used == 0
    }

    fn capacity(&self) -> usize {
        self.mem.capacity()
    }

    fn text(&self) -> &[u8] {
        &self.mem[..self.used]
    }

    fn clear(&mut self) {
        self.used = 0;
    }

    fn truncate(&mut self, at: usize) {
        self.used = self.used.min(at);
    }

    /// The first `cut` bytes gone, the rest moved to the front.
    fn dropped_front(&mut self, cut: usize) {
        self.mem.copy_within(cut..self.used, 0);
        self.used -= cut;
    }

    /// At least `size` bytes of memory.
    fn grown_to(&mut self, size: usize) {
        if self.mem.capacity() < size {
            self.mem.reserve_exact(size - self.mem.len());
        }
    }

    /// The memory back to `size` bytes when it grew past them.
    fn shrunk_to(&mut self, size: usize) {
        if self.mem.capacity() > size && self.used <= size {
            self.mem.truncate(size);
            self.mem.shrink_to(size);
        }
    }

    /// `data` appended: copied over what was initialized and appended past
    /// it, so the room past `data` stays unzeroed (a program's one `println`
    /// zeroes nothing).
    fn extend_from_slice(&mut self, data: &[u8]) {
        let end = self.used + data.len();
        if end > self.mem.capacity() {
            self.grown_to(end.max(self.mem.capacity() * 2));
        }
        let inside = (self.mem.len() - self.used).min(data.len());
        self.mem[self.used..self.used + inside].copy_from_slice(&data[..inside]);
        self.mem.extend_from_slice(&data[inside..]);
        self.used = end;
    }

    /// Room for `end` bytes in the length, which grows by at least
    /// [`OUT_UNCOPIED`] (zeroed where nothing was written), so the prints
    /// after it find theirs there ([`Buffered::put`]), and a program that
    /// prints a few lines zeroes no more.
    fn written_to(&mut self, end: usize) {
        if end > self.mem.capacity() {
            self.grown_to(end.max(self.mem.capacity() * 2));
        }
        if end > self.mem.len() {
            let len = (end + OUT_UNCOPIED).min(self.mem.capacity());
            self.mem.resize(len, 0);
        }
    }

    /// `text` put in at `at`, what followed moved after it.
    fn inserted(&mut self, at: usize, text: &[u8]) {
        let end = self.used + text.len();
        self.written_to(end);
        self.mem.copy_within(at..self.used, at + text.len());
        self.mem[at..at + text.len()].copy_from_slice(text);
        self.used = end;
    }
}

/// One thread's buffer and where the unit in progress began (D5.2, D5.3).
struct Buf {
    /// What was written and not yet emptied.
    bytes: Room,
    /// What sets this buffer off the common call ([`IN_CALL`], [`HOLDING`],
    /// [`WHOLE`], [`KEPT`]), in one byte: a call that finds it 0 and leaves
    /// it [`IN_CALL`] takes the short way.
    state: u8,
    /// Inside a call, where its text began.
    call_start: usize,
    /// How deep in `whole` blocks (D5.3), and where the outermost began.
    whole: u32,
    whole_start: usize,
    /// A failure at a point that is no call of the program, thrown by this
    /// thread's next `print`, `println` or `flush` (D6).
    kept: Option<WriteError>,
    /// A failed write while the call in progress spilled, thrown at its end.
    failed: Option<WriteError>,
}

/// [`Buf::state`]: inside a call; still set when its thread finds it outside
/// a call, the call panicked ([`Mine::recovered`]).
const IN_CALL: u8 = 1;
/// The unit in progress outgrew the buffer and holds the descriptor: it
/// writes through to its end (D5.2, D5.3).
const HOLDING: u8 = 2;
/// Inside a `whole` block ([`Buf::whole`] above 0).
const WHOLE: u8 = 4;
/// A failure is kept ([`Buf::kept`]).
const KEPT: u8 = 8;

/// How much a buffer holds before it is emptied (D5.1: not part of the
/// contract).
#[cfg(not(kani))]
const OUT_SIZE: usize = 65536;

/// The `cfg(kani)` arm of [`OUT_SIZE`] (ADR-proof-kani-v1 D4 amendment 7):
/// CBMC's simplifier overflows its stack on the copy that grows a 64 KiB
/// buffer, and no contract names the size.
#[cfg(kani)]
const OUT_SIZE: usize = 1024;

/// A piece of a call this long is not copied: it goes out with the buffer in
/// one `writev` (D5.1).
const OUT_UNCOPIED: usize = 4096;

/// How far a `whole` block grows its buffer before it takes the descriptor
/// and writes through (D5.3: a bound of `std`'s, not part of the contract).
const OUT_WHOLE: usize = 1 << 20;

thread_local! {
    /// This thread's buffer. Its memory is taken at the first print.
    static MINE: crate::rt::Kept<Mine> = const {
        crate::rt::kept(Mine {
            buf: std::cell::RefCell::new(Buf {
                bytes: Room {
                    mem: Vec::new(),
                    used: 0,
                },
                state: 0,
                call_start: 0,
                whole: 0,
                whole_start: 0,
                kept: None,
                failed: None,
            }),
            nested: std::cell::Cell::new(false),
            staged: std::cell::RefCell::new(Vec::new()),
            thrown: std::cell::Cell::new(None),
        })
    };
}

thread_local! {
    /// **This thread's buffer's memory between its borrows** (D5.1): open,
    /// its free room is where [`out_put_fast`] copies a print of text or
    /// bytes. No destructor, so reaching it costs no check; [`Mine`]'s frees
    /// the memory.
    static WINDOW: byte_window::Window = const { byte_window::Window::new() };
}

/// **The thread's buffer, borrowed**, its memory lent to it by [`WINDOW`]
/// for the borrow and given back at its end ([`lent_in`], [`lent_out`]).
/// Between borrows the window holds the memory, and a call on the common way
/// ([`out_mine`]) writes there without taking it. A panic inside a call
/// leaves the state [`IN_CALL`], so the window stays closed until
/// [`Mine::recovered`].
struct OutBorrow<'a>(std::cell::RefMut<'a, Buf>);

impl<'a> OutBorrow<'a> {
    #[inline]
    fn new(mut buf: std::cell::RefMut<'a, Buf>) -> OutBorrow<'a> {
        lent_in(&mut buf);
        OutBorrow(buf)
    }
}

impl Drop for OutBorrow<'_> {
    #[inline]
    fn drop(&mut self) {
        lent_out(&mut self.0);
    }
}

impl std::ops::Deref for OutBorrow<'_> {
    type Target = Buf;
    fn deref(&self) -> &Buf {
        &self.0
    }
}

impl std::ops::DerefMut for OutBorrow<'_> {
    fn deref_mut(&mut self) -> &mut Buf {
        &mut self.0
    }
}

/// [`OutBorrow`] of a buffer already borrowed, inside a call.
struct Lent<'b>(&'b mut Buf);

impl<'b> Lent<'b> {
    fn new(buf: &'b mut Buf) -> Lent<'b> {
        lent_in(buf);
        Lent(buf)
    }
}

impl Drop for Lent<'_> {
    fn drop(&mut self) {
        lent_out(self.0);
    }
}

/// **The memory moved from [`WINDOW`] to the buffer**, where the window
/// holds it. The memory is the window's or the buffer's, never both's: the
/// buffer's is empty where the window holds some (a panic between
/// [`lent_in`] and [`lent_out`] leaves it in the buffer, and the next borrow
/// finds it there).
#[inline]
fn lent_in(buf: &mut Buf) {
    if let Some((mem, used)) = WINDOW.with(byte_window::Window::taken) {
        buf.bytes.mem = mem;
        buf.bytes.used = used;
    }
}

/// **The memory given back to [`WINDOW`]**, the window open where the
/// buffer is in no call, `whole` block, held unit or kept failure (state 0).
#[inline]
fn lent_out(buf: &mut Buf) {
    let open = buf.state == 0;
    let used = std::mem::take(&mut buf.bytes.used);
    let mem = std::mem::take(&mut buf.bytes.mem);
    WINDOW.with(|window| window.give(mem, used, open));
}

impl Drop for Mine {
    /// The buffer's memory freed with its thread; a print after this finds
    /// the window closed and [`MINE`] gone, and writes unbuffered.
    fn drop(&mut self) {
        drop(WINDOW.with(byte_window::Window::take));
    }
}

impl Mine {
    /// The buffer, unless it is borrowed: inside a call of this thread. Its
    /// memory goes back to the window at the end.
    fn held(&self) -> Option<OutBorrow<'_>> {
        self.buf.try_borrow_mut().ok().map(OutBorrow::new)
    }

    /// What the descriptor's lock knows this thread's buffer by.
    fn id(&self) -> usize {
        std::ptr::from_ref(self) as usize
    }

    /// The buffer, unless this thread is inside a call of its own (a
    /// `Display` that prints or writes to standard error); a call that
    /// panicked is cleared first.
    fn outside(&self) -> Option<OutBorrow<'_>> {
        let mut buf = self.held()?;
        if buf.in_call() {
            self.recovered(&mut buf);
        }
        Some(buf)
    }

    /// **The buffer after a panic of its thread inside a call**: the call's
    /// text and what was nested in it dropped, a descriptor it held let go,
    /// the thread out of the call. Only memory of the process, nothing
    /// written (ADR-348 D2).
    #[cold]
    #[inline(never)]
    fn recovered(&self, buf: &mut Buf) {
        buf.state &= !IN_CALL;
        buf.failed = None;
        self.nested.set(false);
        if let Ok(mut staged) = self.staged.try_borrow_mut() {
            staged.clear();
        }
        match buf.holding() {
            true => {
                buf.state &= !HOLDING;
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

/// **Standard output's descriptor**, a copy taken at the first write so that
/// a write is one system call; the lock a buffer is emptied under (D5.5: a
/// pipe write of more than 4096 bytes is not atomic). `holder` is the buffer
/// whose unit writes through (D5.2, D5.3): the others wait for its end.
struct Fd {
    #[cfg_attr(all(target_arch = "wasm32", target_os = "unknown"), allow(dead_code))]
    file: Option<Descriptor>,
    holder: usize,
}

static FD: crate::rt::sync::Mutex<Fd> = crate::rt::sync::Mutex::new(Fd {
    file: None,
    holder: 0,
});

/// Rung when a unit that wrote through lets the descriptor go.
static FD_FREE: crate::rt::sync::Condvar = crate::rt::sync::Condvar::new();

/// The descriptor, for the buffer `id`, once no other unit writes through.
fn fd(id: usize) -> crate::rt::sync::MutexGuard<'static, Fd> {
    let mut fd = FD.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    while fd.holder != 0 && fd.holder != id {
        fd = FD_FREE
            .wait(fd)
            .unwrap_or_else(|poisoned| poisoned.into_inner());
    }
    fd
}

/// What [`Fd`] writes to: standard output's descriptor as a file of its own.
#[cfg(not(kani))]
type Descriptor = std::fs::File;

/// The `cfg(kani)` arm of [`Descriptor`] (ADR-proof-kani-v1 D4 amendment 7,
/// ADR-platform-layer-v1): Kani models neither `fcntl` nor `write`, so the
/// descriptor copy and the write are one primitive whose result is
/// arbitrary.
#[cfg(kani)]
type Descriptor = KaniOut;

/// **Standard output's descriptor taken** (a platform call,
/// ADR-platform-layer-v1): Rust's own buffer is emptied first, so what
/// `std`'s Rust wrote with `print!` keeps its place, then the descriptor is
/// copied.
#[cfg(not(any(kani, all(target_arch = "wasm32", target_os = "unknown"))))]
fn descriptor_taken() -> Result<Descriptor, WriteError> {
    let out = std::io::stdout();
    let _ = std::io::Write::flush(&mut out.lock());
    stdout_file(&out)
}

/// The `cfg(kani)` arm of [`descriptor_taken`] (ADR-proof-kani-v1 D4
/// amendment 7): the copy and the write are one primitive, so the copy is
/// taken here and whether it works shows at each write, whose result is
/// arbitrary ([`KaniOut`]). Rust's own handle is not reached: Kani unwinds
/// its lazy start and its lock.
#[cfg(kani)]
fn descriptor_taken() -> Result<Descriptor, WriteError> {
    Ok(KaniOut)
}

/// Standard output's descriptor, as a file of its own (a platform call,
/// ADR-platform-layer-v1).
#[cfg(all(unix, not(kani)))]
fn stdout_file(out: &std::io::Stdout) -> std::io::Result<std::fs::File> {
    use std::os::fd::AsFd;
    Ok(std::fs::File::from(out.as_fd().try_clone_to_owned()?))
}

/// No descriptor off Unix: the target offers none (ADR-284 D25).
#[cfg(not(any(unix, kani, all(target_arch = "wasm32", target_os = "unknown"))))]
fn stdout_file(_out: &std::io::Stdout) -> std::io::Result<std::fs::File> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// **Standard output's write error**, named once: what [`Fd::write`] gives
/// and the buffer code keeps (D6) and throws through [`print_error`].
#[cfg(not(kani))]
type WriteError = std::io::Error;

/// The `cfg(kani)` arm of [`WriteError`] (ADR-proof-kani-v1 D4 amendment 9,
/// ADR-platform-layer-v1): a plain message, no payload behind a pointer.
/// CBMC cannot rule out the `Custom` branch of `io::Error`'s packed
/// representation, and its drop alone costs the verdict.
#[cfg(kani)]
#[derive(Debug)]
struct WriteError(&'static str);

#[cfg(kani)]
impl std::fmt::Display for WriteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// A write error with a message of `std`'s own (`"formatter error"`,
/// `"lost failure"`).
#[cfg(not(kani))]
fn write_error(message: &'static str) -> WriteError {
    std::io::Error::other(message)
}

/// The `cfg(kani)` arm of [`write_error`] (ADR-proof-kani-v1 D4 amendment 9).
#[cfg(kani)]
fn write_error(message: &'static str) -> WriteError {
    WriteError(message)
}

/// **Standard output under `cfg(kani)`** (ADR-proof-kani-v1 D4 amendments 7
/// and 8): the descriptor, taken without a platform call; what a write to it
/// gives is decided in [`Fd::write`]'s `cfg(kani)` arm.
#[cfg(kani)]
struct KaniOut;

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
impl Fd {
    /// The descriptor, taken at the first write; `Auto` decided then (D1).
    /// A target without descriptors (`wasm32-unknown-unknown`) has none to
    /// take: `Unsupported`.
    fn file(&mut self) -> Result<&mut Descriptor, WriteError> {
        if self.file.is_none() {
            by_line();
            self.file = Some(descriptor_taken()?);
        }
        match self.file.as_mut() {
            Some(file) => Ok(file),
            None => unreachable!("the descriptor was taken just above"),
        }
    }

    /// The pieces, in order, in as few `writev` calls as the system takes;
    /// nothing to write is no call.
    #[cfg(not(kani))]
    fn write<const N: usize>(&mut self, pieces: [&[u8]; N]) -> Result<(), WriteError> {
        use std::io::Write;
        let file = self.file()?;
        if pieces.iter().all(|piece| piece.is_empty()) {
            return Ok(());
        }
        let mut slices = pieces.map(std::io::IoSlice::new);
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

    /// The `cfg(kani)` arm of `write` (ADR-proof-kani-v1 D4 amendments 8
    /// and 9, ADR-platform-layer-v1): all pieces written or a plain
    /// [`WriteError`], arbitrary; no partial count, no retry loop. Nothing to
    /// write is no call.
    #[cfg(kani)]
    fn write<const N: usize>(&mut self, pieces: [&[u8]; N]) -> Result<(), WriteError> {
        self.file()?;
        if pieces.iter().all(|piece| piece.is_empty()) {
            return Ok(());
        }
        if kani::any() {
            Ok(())
        } else {
            Err(write_error("other error"))
        }
    }
}

/// **Standard output on `wasm32-unknown`** (#4380): no descriptor, the
/// host's `env.nikaia_write` (`host-io`, ADR-platform-layer-v1). Rust's own
/// `stdout()` there drops every byte. `Auto` is decided at the first write,
/// as it is natively.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
impl Fd {
    /// The pieces, in order, each handed to the host; nothing to write is no
    /// call.
    fn write<const N: usize>(&mut self, pieces: [&[u8]; N]) -> Result<(), WriteError> {
        by_line();
        for piece in pieces {
            host_write(host_io::STDOUT, piece);
        }
        Ok(())
    }
}

/// Whether standard output is a terminal, for `Auto` (D1). On Linux the
/// `ioctl` itself, through `rustix` (ADR-platform-layer-v1): `std`'s answer
/// calls libc's `isatty`, a symbol the dynamic loader looks up at every start
/// of every program, about 530 instructions (#4515).
#[cfg(all(target_os = "linux", not(kani)))]
fn stdout_is_terminal() -> bool {
    rustix::termios::isatty(std::io::stdout())
}

/// Whether standard output is a terminal, for `Auto` (D1).
#[cfg(not(any(
    kani,
    target_os = "linux",
    all(target_arch = "wasm32", target_os = "unknown")
)))]
fn stdout_is_terminal() -> bool {
    use std::io::IsTerminal;
    std::io::stdout().is_terminal()
}

/// The `cfg(kani)` arm of [`stdout_is_terminal`] (ADR-proof-kani-v1 D4
/// amendment 7): Kani models no `isatty`, so both answers are checked.
#[cfg(kani)]
fn stdout_is_terminal() -> bool {
    kani::any()
}

/// **`Auto` is by line on `wasm32-unknown`** (#4380): there is no terminal to
/// ask, and the host's console takes lines, so standard output is taken as
/// one.
#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
fn stdout_is_terminal() -> bool {
    true
}

/// `MODE`'s values: by block, by line, `Auto` not yet decided (D1). By block
/// is the gate's open state, so [`out_put_fast`] tests the mode and the room
/// in one compare.
const BLOCK: u8 = 0;
const LINE: u8 = 1;
const AUTO: u8 = 2;

/// **The buffering mode** (D1), one for the process: `io::stdout().buffering`
/// sets it, the first write decides `Auto`.
static MODE: byte_window::Gate = byte_window::Gate::new(AUTO);

/// Whether every call is emptied at its end (D1 `Line`, D5.4); `Auto`
/// decided where undecided, by the Nikaia rule (`runtime/stdout.nika`).
#[inline]
fn by_line() -> bool {
    match MODE.get() {
        LINE => true,
        BLOCK => false,
        _ => by_line_decided(),
    }
}

#[cold]
#[inline(never)]
fn by_line_decided() -> bool {
    let line =
        crate::runtime::line_buffered(&crate::runtime::Buffering::Auto, stdout_is_terminal());
    let mode = if line { LINE } else { BLOCK };
    MODE.set_if(AUTO, mode);
    MODE.get() == LINE
}

impl Buf {
    fn in_call(&self) -> bool {
        self.state & IN_CALL != 0
    }

    fn holding(&self) -> bool {
        self.state & HOLDING != 0
    }

    /// The failure kept (D6), taken.
    fn kept_taken(&mut self) -> Option<WriteError> {
        self.state &= !KEPT;
        self.kept.take()
    }

    /// Where an emptying may cut: before the unit in progress, a call or a
    /// `whole` block (D5.2, D5.3), or everything once the unit holds the
    /// descriptor and writes through.
    fn cut(&self) -> usize {
        match (self.holding(), self.whole > 0, self.in_call()) {
            (true, _, _) => self.bytes.len(),
            (false, true, _) => self.whole_start,
            (false, false, true) => self.call_start,
            (false, false, false) => self.bytes.len(),
        }
    }

    /// What lies before the unit in progress, written in one `write` under
    /// the descriptor's lock; gone afterwards whether or not it failed, so a
    /// failure is thrown once and not again at every point.
    fn empty(&mut self, id: usize) -> Result<(), WriteError> {
        let cut = self.cut();
        if cut == 0 {
            return Ok(());
        }
        let wrote = fd(id).write([&self.bytes.text()[..cut]]);
        self.dropped(cut);
        wrote
    }

    /// The first `cut` bytes gone, the starts moved with the rest.
    fn dropped(&mut self, cut: usize) {
        match cut == self.bytes.len() {
            true => self.bytes.clear(),
            false => {
                self.bytes.dropped_front(cut);
            }
        }
        self.call_start = self.call_start.saturating_sub(cut);
        self.whole_start = self.whole_start.saturating_sub(cut);
        // Memory a `whole` block or a nested print's text grew is given back,
        // so a call's room is [`OUT_SIZE`] again.
        if self.whole == 0 {
            self.bytes.shrunk_to(OUT_SIZE);
        }
    }

    /// **A piece that does not fit** (D5.2, D5.3): what came before the unit
    /// is emptied first; then the piece is appended where it fits, a `whole`
    /// block grows up to [`OUT_WHOLE`]; else the unit takes the descriptor and
    /// writes through to its end, the buffer and the piece in one `writev`.
    #[cold]
    #[inline(never)]
    fn spill(&mut self, id: usize, data: &[u8]) -> Result<(), WriteError> {
        // The thread's first print: the buffer's memory taken. A piece that
        // fits the capacity, but not yet the length ([`Room`]), goes in as
        // [`Buffered::put`] would put it.
        if self.bytes.capacity() < OUT_SIZE {
            self.bytes.grown_to(OUT_SIZE);
        }
        if data.len() < OUT_UNCOPIED && self.bytes.len() + data.len() <= self.bytes.capacity() {
            self.bytes.extend_from_slice(data);
            return Ok(());
        }
        if self.holding() {
            if self.bytes.len() + data.len() <= OUT_SIZE {
                self.bytes.extend_from_slice(data);
                return Ok(());
            }
            let wrote = fd(id).write([self.bytes.text(), data]);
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
        self.state |= HOLDING;
        let wrote = fd.write([self.bytes.text(), data]);
        let all = self.bytes.len();
        self.dropped(all);
        wrote
    }

    /// **The end of a unit** (D5.2-D5.4): one that wrote through writes the
    /// rest and lets the descriptor go; by line, the buffer is emptied.
    fn unit_ended(&mut self, id: usize) -> Result<(), WriteError> {
        if self.holding() {
            let mut fd = fd(id);
            let wrote = fd.write([self.bytes.text()]);
            self.bytes.clear();
            self.call_start = 0;
            self.whole_start = 0;
            self.state &= !HOLDING;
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

    /// [`Put::put`] of a piece of [`OUT_UNCOPIED`] bytes or more, which the
    /// thread's buffer writes uncopied.
    fn put_long(&mut self, data: &[u8]) -> std::fmt::Result {
        self.put(data)
    }
}

/// **What a print writes**: formatted text or bytes as they are.
trait Fill: Copy {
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
        match self.len() < OUT_UNCOPIED {
            true => into.put(self),
            false => into.put_long(self),
        }
    }
}

/// **The formatter's target**: the thread's buffer, appended to in place,
/// in its memory where [`WINDOW`] holds it, the window closed for the call.
struct Buffered<'a> {
    buf: &'a mut Buf,
    id: usize,
    window: &'a byte_window::Window,
}

impl Put for Buffered<'_> {
    #[inline]
    fn put(&mut self, data: &[u8]) -> std::fmt::Result {
        // The buffer's memory is [`OUT_SIZE`] outside a `whole` block
        // ([`Buf::dropped`]). A piece that does not fit [`Buf::spill`]
        // writes uncopied where it is long.
        if self.window.put_in(data) {
            return Ok(());
        }
        put_spilled(self.buf, self.id, data)
    }

    fn put_long(&mut self, data: &[u8]) -> std::fmt::Result {
        put_spilled(self.buf, self.id, data)
    }
}

/// [`Buffered::put`] of a piece that does not fit: out of line, so the common
/// put saves no register.
#[cold]
#[inline(never)]
fn put_spilled(buf: &mut Buf, id: usize, data: &[u8]) -> std::fmt::Result {
    let buf = Lent::new(buf);
    let buf = &mut *buf.0;
    match buf.spill(id, data) {
        Ok(()) => Ok(()),
        Err(error) => {
            buf.failed = Some(error);
            Err(std::fmt::Error)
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
fn out_written<const NEWLINE: bool>(args: std::fmt::Arguments<'_>) -> Result<(), IoError> {
    out_call::<NEWLINE>(args)
}

/// [`out_written`] of bytes as they are (`print_bytes`).
fn out_append(data: &[u8], newline: bool) -> Result<(), IoError> {
    match newline {
        true => out_call::<true>(data),
        false => out_call::<false>(data),
    }
}

/// What a call on the thread's buffer came to: written, or thrown, with its
/// failure in [`Mine::thrown`].
const WRITTEN: bool = true;

#[inline(always)]
fn out_call<const NEWLINE: bool>(what: impl Fill) -> Result<(), IoError> {
    match MINE.try_with(|mine| out_mine::<NEWLINE>(mine, what)) {
        Ok(WRITTEN) => Ok(()),
        Ok(_) => Err(out_thrown()),
        Err(_) => out_unbuffered(what, NEWLINE),
    }
}

/// **The failure of the call that just ended**, from [`Mine::thrown`].
#[cold]
#[inline(never)]
fn out_thrown() -> IoError {
    MINE.try_with(|mine| mine.thrown.take())
        .ok()
        .flatten()
        .unwrap_or_else(|| print_error(write_error("lost failure"), STDOUT))
}

/// A call's failure, kept for [`out_thrown`].
#[cold]
#[inline(never)]
fn out_throws(mine: &Mine, result: Result<(), IoError>) -> bool {
    match result {
        Ok(()) => WRITTEN,
        Err(error) => {
            mine.thrown.set(Some(error));
            !WRITTEN
        }
    }
}

/// **A call on its thread's buffer** (D5.1, D5.2). No guard of its own: a
/// panic in a `Display` leaves the buffer inside the call, and whoever takes
/// it next drops the call's text ([`Mine::recovered`]).
///
/// The buffer's memory stays in it, except that the second print of text or
/// bytes in a row lends it to [`WINDOW`], whose next such print then copies
/// there: a run of either kind moves no memory, and prints that alternate
/// move none either.
#[inline(always)]
fn out_mine<const NEWLINE: bool>(mine: &Mine, what: impl Fill) -> bool {
    let Ok(mut buf) = mine.buf.try_borrow_mut() else {
        return out_throws(mine, out_nested(mine, what, NEWLINE));
    };
    if buf.state != 0
        && let Some(kept) = out_unusual(mine, &mut buf)
    {
        return out_throws(mine, Err(kept));
    }
    WINDOW.with(|window| {
        // Closed for the call, so a print nested in it goes its own way.
        window.close();
        buf.state |= IN_CALL;
        buf.call_start = window.used();
        let mut into = Buffered {
            buf: &mut buf,
            id: mine.id(),
            window,
        };
        if what.fill(&mut into).is_err() || (NEWLINE && into.put(b"\n").is_err()) {
            return out_throws(mine, out_ended_lent(mine, &mut buf, Err(std::fmt::Error)));
        }
        // The common end: by block, nothing nested, outside `whole`, nothing
        // held or kept.
        if buf.state == IN_CALL && !mine.nested.get() && MODE.get() == BLOCK {
            buf.state = 0;
            window.open();
            return WRITTEN;
        }
        out_throws(mine, out_ended_lent(mine, &mut buf, Ok(())))
    })
}

/// [`out_ended_call`] with the buffer's memory lent to it.
#[cold]
#[inline(never)]
fn out_ended_lent(mine: &Mine, buf: &mut Buf, formatted: std::fmt::Result) -> Result<(), IoError> {
    let buf = Lent::new(buf);
    out_ended_call(mine, buf.0, formatted)
}

/// Before a call, off the common case: a call of this thread that panicked
/// is cleared, a failure kept from a point is thrown (D6).
#[cold]
#[inline(never)]
fn out_unusual(mine: &Mine, buf: &mut Buf) -> Option<IoError> {
    let buf = Lent::new(buf);
    let buf = &mut *buf.0;
    if buf.in_call() {
        mine.recovered(buf);
    }
    buf.kept_taken().map(|kept| print_error(kept, STDOUT))
}

/// **A print after its thread's buffer is gone** (a print from a thread's
/// end): written at once, as one unit, under the descriptor's lock.
#[cold]
#[inline(never)]
fn out_unbuffered(what: impl Fill, newline: bool) -> Result<(), IoError> {
    let mut text = Staged(Vec::new());
    if what.fill(&mut text).is_err() {
        return Err(print_error(write_error("formatter error"), STDOUT));
    }
    if newline {
        text.0.push(b'\n');
    }
    fd(usize::MAX)
        .write([&text.0])
        .map_err(|error| print_error(error, STDOUT))
}

/// **The call's end** off the common case (D5.2): what a print nested in it
/// wrote goes before its text, then the unit ends unless a `whole` block goes
/// on.
#[cold]
#[inline(never)]
fn out_ended_call(mine: &Mine, buf: &mut Buf, formatted: std::fmt::Result) -> Result<(), IoError> {
    let failed = buf.failed.take();
    if mine.nested.replace(false) {
        let text = std::mem::take(&mut *mine.staged.borrow_mut());
        let at = buf.call_start;
        buf.bytes.inserted(at, &text);
    }
    let wrote = match (formatted, failed) {
        // The call threw (D6): its text goes with it, so a later point or the
        // program's end does not write it again and throw a failure the
        // program already caught (ADR-392 D1).
        (_, Some(error)) => {
            if !buf.holding() {
                buf.bytes.truncate(buf.call_start);
            }
            Err(error)
        }
        (Err(_), None) => {
            if !buf.holding() {
                buf.bytes.truncate(buf.call_start);
            }
            Err(write_error("formatter error"))
        }
        (Ok(()), None) => Ok(()),
    };
    buf.state &= !IN_CALL;
    let ended = match buf.whole {
        0 => buf.unit_ended(mine.id()),
        _ => Ok(()),
    };
    wrote.and(ended).map_err(|error| print_error(error, STDOUT))
}

/// **A print reached from inside a print on the same thread** (D5.1): a
/// `Display` that prints. Its text is staged; the outer call puts it before
/// its own.
#[cold]
#[inline(never)]
fn out_nested(mine: &Mine, what: impl Fill, newline: bool) -> Result<(), IoError> {
    let mut text = Staged(Vec::new());
    if what.fill(&mut text).is_err() {
        return Err(print_error(write_error("formatter error"), STDOUT));
    }
    if newline {
        text.0.push(b'\n');
    }
    mine.staged.borrow_mut().extend_from_slice(&text.0);
    mine.nested.set(true);
    Ok(())
}

/// **A point of D3 that is no call of the program** (D5.5): a thread about
/// to park, a blocking read of standard input, standard error about to be
/// written, a child about to start, a task's end or suspension (D3.6, D3.7),
/// a panic (D5.6). This thread's buffer is emptied up to the unit in
/// progress; a failure is kept for its next `print`, `println` or `flush`
/// (D6). With nothing held it costs a test; inside a call of its own (a
/// `Display` that writes to standard error) the buffer is the call's, and the
/// call's end empties it where it would.
pub(crate) fn out_point() {
    let _ = MINE.try_with(|mine| {
        if let Some(mut buf) = mine.outside()
            && !buf.bytes.is_empty()
        {
            kept_on_failure(mine, &mut buf);
        }
    });
}

/// **A panic on this thread** (D5.6), before its message on standard error:
/// the point of [`out_point`]. Inside a call (a `Display` that panicked) a
/// descriptor the call holds is let go, since another thread may wait for it
/// (D5.2); the call's text is dropped when the buffer is next taken.
pub(crate) fn out_panicked() {
    let _ = MINE.try_with(|mine| match mine.held() {
        Some(mut buf) => {
            if buf.in_call() {
                mine.recovered(&mut buf);
            }
            kept_on_failure(mine, &mut buf);
        }
        None => fd_let_go(mine.id()),
    });
}

/// The buffer emptied, a failure kept (the first one) for its thread (D6).
fn kept_on_failure(mine: &Mine, buf: &mut Buf) {
    if let Err(error) = buf.empty(mine.id())
        && buf.kept.is_none()
    {
        buf.kept = Some(error);
        buf.state |= KEPT;
    }
}

/// **A runtime thread that ends empties its own buffer** (D5.5), as a step of
/// its end; a failure is thrown at the program's end ([`out_ended`]), there
/// being no next call to throw it.
pub(crate) fn out_thread_ended() {
    let _ = MINE.try_with(|mine| {
        let Some(mut buf) = mine.outside() else {
            return;
        };
        buf.whole = 0;
        buf.state &= !WHOLE;
        let failed = buf.kept_taken().map_or_else(|| buf.empty(mine.id()), Err);
        if let Err(error) = failed {
            ENDED
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .get_or_insert(error);
        }
    });
}

/// A failure of a thread that ended, thrown at the program's end (D6).
static ENDED: crate::rt::sync::Mutex<Option<WriteError>> = crate::rt::sync::Mutex::new(None);

/// **`io::stdout().flush()`** (D2): the calling thread's buffer, written now;
/// a failure kept from a point is thrown first. The platform write under the
/// Nikaia method (`runtime/stdout.nika`, ADR-platform-layer-v1).
pub fn out_flush() -> Result<(), IoError> {
    let wrote = MINE.try_with(|mine| match mine.outside() {
        Some(mut buf) => buf.kept_taken().map_or_else(|| buf.empty(mine.id()), Err),
        None => Ok(()),
    });
    wrote
        .unwrap_or(Ok(()))
        .map_err(|error| print_error(error, STDOUT))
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
    MODE.set(mode);
}

/// **A `whole` block begins** (D5.3): the calls until its end are one unit.
pub fn out_whole_begin() {
    let _ = MINE.try_with(|mine| {
        if let Some(mut buf) = mine.outside() {
            if buf.whole == 0 {
                buf.whole_start = buf.bytes.len();
            }
            buf.whole += 1;
            buf.state |= WHOLE;
        }
    });
}

/// **A `whole` block ends** (D5.3), by its end or by a throw: the unit is
/// complete; one that wrote through lets the descriptor go, by line it is
/// emptied (D5.4). A failure there is thrown.
pub fn out_whole_end() -> Result<(), IoError> {
    let wrote = MINE.try_with(|mine| match mine.outside() {
        Some(mut buf) => {
            buf.whole = buf.whole.saturating_sub(1);
            if buf.whole == 0 {
                buf.state &= !WHOLE;
            }
            match buf.whole {
                0 => buf.unit_ended(mine.id()),
                _ => Ok(()),
            }
        }
        None => Ok(()),
    });
    wrote
        .unwrap_or(Ok(()))
        .map_err(|error| print_error(error, STDOUT))
}

/// **The end of the program** (D3.5): the ending thread's buffer written, as
/// a step of the runtime's end path (`rt::Started::finish`), not a `Drop`
/// (ADR-348 D2); every other thread emptied its own at its points. A failure
/// there, one kept and not yet thrown, or one of a thread that ended, ends
/// the program as an `io::IoError` leaving `main` does (D6).
pub fn out_ended() {
    let mut failed = ENDED
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    let wrote = MINE.try_with(|mine| match mine.outside() {
        Some(mut buf) => {
            buf.whole = 0;
            buf.state &= !WHOLE;
            buf.kept_taken().map_or_else(|| buf.empty(mine.id()), Err)
        }
        None => Ok(()),
    });
    if let Ok(Err(error)) = wrote {
        failed.get_or_insert(error);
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
        within: None,
        deadline: None,
        fails: std::marker::PhantomData,
    }
}

/// **`io::lines(within: d)`** (ADR-external-waits-v1 D1, D2): [`lines`],
/// each step waiting at most `d` for its line. A step that waits longer
/// throws [`crate::task::TimedOut`], which resumes: what the step read stays
/// in the buffer, and the next step reads on from it.
#[cfg(feature = "async-io")]
pub async fn lines_within(
    within: crate::time::Duration,
    numbered: bool,
) -> Lines<std::sync::Arc<crate::tether::Keep>, ReadFailed> {
    if !numbered {
        with_held(|held| held.lines = None);
    }
    Lines {
        _shared: (),
        pool: None,
        within: Some(within),
        deadline: None,
        fails: std::marker::PhantomData,
    }
}

/// **How a walk of standard input fails a step** (ADR-external-waits-v1 D2):
/// [`IoError`] for the walks without a deadline, [`ReadFailed`]
/// for those with one, whose step also runs out of time.
pub trait StepFails: From<IoError> {
    /// Whether a step can run out of time: a walk whose step cannot is
    /// compiled without the wait, its deadline and the clock
    /// (ADR-external-waits-v1 D3).
    const TIMED: bool;

    /// The step's failure once its deadline has passed.
    fn timed_out() -> Self;
}

impl StepFails for IoError {
    const TIMED: bool = false;

    /// Never reached: a walk without a deadline does not wait for one.
    fn timed_out() -> Self {
        IoError::timed_out()
    }
}

impl IoError {
    /// What a walk without a deadline would say had it one that ran out.
    fn timed_out() -> IoError {
        IoError::of(std::io::ErrorKind::TimedOut.into(), STDIN)
    }
}

#[cfg(feature = "async-io")]
impl StepFails for ReadFailed {
    const TIMED: bool = true;

    fn timed_out() -> Self {
        ReadFailed::TimedOut(crate::task::TimedOut)
    }
}

/// **Whether standard input has something to read before `deadline`**
/// (ADR-external-waits-v1 D1): always where there is none; else a readiness
/// registration on its descriptor with the time left on it, so a wait that
/// runs out reads nothing and leaves the buffer as it was. A descriptor the
/// poller cannot watch (a file, `/dev/null`) is always ready.
#[cfg(feature = "async-io")]
async fn ready_by(deadline: Option<std::time::Instant>) -> bool {
    let Some(deadline) = deadline else {
        return true;
    };
    out_point();
    let left = deadline.saturating_duration_since(std::time::Instant::now());
    if left.is_zero() {
        return false;
    }
    crate::rt::io::waiting(&std::io::stdin(), crate::rt::Interest::Readable, Some(left))
        .await
        .unwrap_or(true)
}

#[cfg(not(feature = "async-io"))]
async fn ready_by(_deadline: Option<std::time::Instant>) -> bool {
    true
}

/// The wait of a step with a deadline is boxed where it is awaited, so a
/// step without one carries no room for it in its own state, which is moved
/// once per line (ADR-external-waits-v1 D3).
///
/// When a step that first waits now gives up: `within` from now. A step
/// that finds its line in the buffer never asks, so a walk without a deadline
/// reads no clock (ADR-external-waits-v1 D3).
fn deadline_of(within: crate::time::Duration) -> std::time::Instant {
    std::time::Instant::now() + within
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

/// **`io::read_line(within: d)`** (ADR-external-waits-v1 D1, D4): a line,
/// or [`crate::task::TimedOut`] once `d` has passed before a whole line came.
/// The part of a line read so far stays in the buffer, so the next read hands
/// out the whole line.
#[cfg(feature = "async-io")]
pub async fn read_line_within(
    within: crate::time::Duration,
) -> Result<Option<crate::block::Text>, ReadFailed> {
    let deadline = std::time::Instant::now() + within;
    loop {
        if let Some(line) = with_held(Held::take_a_line) {
            return Ok(Some(line?));
        }
        if with_held(|held| held.ended) {
            return Ok(None);
        }
        refill_until(deadline).await?;
    }
}

/// **`io::read_exact(n; within: d)`** (ADR-external-waits-v1 D1, D4):
/// [`read_exact`] with a deadline; the bytes read so far stay buffered.
#[cfg(feature = "async-io")]
pub async fn read_exact_within(
    n: i64,
    within: crate::time::Duration,
) -> Result<crate::bytes::Bytes, ReadFailed> {
    let deadline = std::time::Instant::now() + within;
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
            )
            .into());
        }
        refill_until(deadline).await?;
    }
}

/// **`io::read(within: d)`** (ADR-external-waits-v1 D1, D4): the rest of
/// standard input, or [`crate::task::TimedOut`] once `d` has passed before it
/// ended; what came so far stays in the buffer the next read starts from.
#[cfg(feature = "async-io")]
pub async fn read_within(
    within: crate::time::Duration,
) -> Result<crate::block::List<u8>, ReadFailed> {
    let deadline = std::time::Instant::now() + within;
    while !with_held(|held| held.ended) {
        refill_until(deadline).await?;
    }
    Ok(crate::block::List::from(with_held(Held::take_rest)))
}

/// **`io::read_to_string(within: d)`** (ADR-external-waits-v1 D1, D4):
/// [`read_within`], checked as text as [`read_to_string`] checks it.
#[cfg(feature = "async-io")]
pub async fn read_to_string_within(
    within: crate::time::Duration,
) -> Result<crate::block::Text, ReadFailed> {
    let deadline = std::time::Instant::now() + within;
    while !with_held(|held| held.ended) {
        refill_until(deadline).await?;
    }
    let bytes = with_held(Held::take_rest);
    String::from_utf8(bytes)
        .map(crate::block::Text::from)
        .map_err(|e| {
            let at = e.utf8_error().valid_up_to();
            BadText::in_whole(STDIN, &crate::bytes::Bytes::from(e.into_bytes()), at).into()
        })
}

/// Standard input, one line at a time, **as bytes** (Part III 17.1,
/// [ADR-not-text-v1](../../../docs/specification/adr/adr-not-text-v1.md)
/// Option D): every line is handed out, text or not, without its `\n`, and a
/// final line without a newline is still a line.
///
/// **Each step hands out a [`ByteLine`]**, the line and whether a `\n` ended
/// it, and **a line longer than `line_cap` fails its step** with
/// [`LineTooLong`], which resumes at the next line
/// ([ADR-byte-lines-v1](../../../docs/specification/adr/adr-byte-lines-v1.md)
/// D1-D3): the reader keeps the line's first `line_cap` bytes and drops the
/// rest as it reads it, so it never holds more than the cap and one buffer of
/// a line. A `line_cap` below 1 stops the program here (D2; the checker
/// refuses a constant one, `NK1400`).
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
pub async fn byte_lines(line_cap: i64) -> ByteLines {
    ByteLines::capped(line_cap, None)
}

/// **`io::byte_lines(within: d)`** (ADR-external-waits-v1 D1, D2):
/// [`byte_lines`], each step waiting at most `d` for its line, and throwing
/// [`crate::task::TimedOut`] after it, which resumes as in [`lines_within`].
#[cfg(feature = "async-io")]
pub async fn byte_lines_within(
    within: crate::time::Duration,
    line_cap: i64,
) -> ByteLines<TimedLineFailed> {
    ByteLines::capped(line_cap, Some(within))
}

/// **A step of `io::byte_lines()`** (ADR-byte-lines-v1 D1): the line without
/// its `\n`, owned, and whether a `\n` ended it, `false` only for a last line
/// the input's end ended.
#[derive(Debug, Clone, PartialEq)]
pub struct ByteLine {
    pub bytes: crate::bytes::Bytes,
    pub ended: bool,
}

/// **What `io::LineTooLong` carries** (ADR-byte-lines-v1 D3): the line's first
/// `line_cap` bytes, its full length without its `\n`, whether a `\n` ended
/// it, and its line, counted from 1 in the reader's count (ADR-not-text-v1
/// D4; 0 once a program asked for none to be counted).
#[derive(Debug, Clone, PartialEq)]
pub struct LongLine {
    pub head: crate::bytes::Bytes,
    pub length: i64,
    pub ended: bool,
    pub line: i64,
}

/// **A line of `io::byte_lines()` longer than its cap** (ADR-byte-lines-v1
/// D3): an error of its own, not a variant of the closed [`IoError`], whose
/// step resumes at the next line.
#[derive(Debug, Clone, PartialEq)]
pub enum LineTooLong {
    Line(LongLine),
}

impl std::fmt::Display for LineTooLong {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let LineTooLong::Line(long) = self;
        write!(
            f,
            "line {} of standard input is {} bytes long, longer than its cap; `line_cap:` raises it",
            long.line, long.length
        )
    }
}

impl std::error::Error for LineTooLong {}

/// **What a step of `io::byte_lines()` fails with**: the input that cannot be
/// read, or a line over its cap (ADR-byte-lines-v1 D3). A program's sum of
/// both takes it apart, and a `catch` sees the one inside, as with
/// [`ReadFailed`].
#[derive(Debug)]
pub enum LineFailed {
    Io(IoError),
    TooLong(LineTooLong),
}

/// **What a step of `io::byte_lines(within:)` fails with** (D4): those two,
/// or the deadline that ran out first.
#[derive(Debug)]
pub enum TimedLineFailed {
    Io(IoError),
    TimedOut(crate::task::TimedOut),
    TooLong(LineTooLong),
}

impl From<IoError> for LineFailed {
    fn from(error: IoError) -> LineFailed {
        LineFailed::Io(error)
    }
}

impl From<LineTooLong> for LineFailed {
    fn from(error: LineTooLong) -> LineFailed {
        LineFailed::TooLong(error)
    }
}

impl From<IoError> for TimedLineFailed {
    fn from(error: IoError) -> TimedLineFailed {
        TimedLineFailed::Io(error)
    }
}

impl From<LineTooLong> for TimedLineFailed {
    fn from(error: LineTooLong) -> TimedLineFailed {
        TimedLineFailed::TooLong(error)
    }
}

impl std::fmt::Display for LineFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LineFailed::Io(e) => e.fmt(f),
            LineFailed::TooLong(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for LineFailed {}

impl std::fmt::Display for TimedLineFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TimedLineFailed::Io(e) => e.fmt(f),
            TimedLineFailed::TimedOut(e) => e.fmt(f),
            TimedLineFailed::TooLong(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for TimedLineFailed {}

impl StepFails for LineFailed {
    const TIMED: bool = false;

    /// Never reached: a walk without a deadline does not wait for one.
    fn timed_out() -> Self {
        LineFailed::Io(IoError::timed_out())
    }
}

#[cfg(feature = "async-io")]
impl StepFails for TimedLineFailed {
    const TIMED: bool = true;

    fn timed_out() -> Self {
        TimedLineFailed::TimedOut(crate::task::TimedOut)
    }
}

/// **What `read(within:)` fails with**: the socket's error, or the deadline
/// that ran out first (ADR-net-serve-v1 D13). Two of `std`'s errors at once, as
/// [`crate::task::Late`] is for `join(within:)`; a program's sum of both takes
/// it apart, and a `catch` sees the one inside. Here, not in `net`, since
/// standard input's timed reads have it where `std` has no sockets (#3828).
#[derive(Debug)]
pub enum ReadFailed {
    Io(IoError),
    TimedOut(crate::task::TimedOut),
}

impl From<IoError> for ReadFailed {
    fn from(error: IoError) -> ReadFailed {
        ReadFailed::Io(error)
    }
}

impl std::fmt::Display for ReadFailed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ReadFailed::Io(e) => e.fmt(f),
            ReadFailed::TimedOut(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for ReadFailed {}

/// `io::bytes()` and `io::bytes(within:)`, standard input in chunks as they
/// arrive, and the `ByteStream` and `TimedByteStream` they hand back: written in Nikaia over [`Stream::stdin`],
/// `runtime/bytes.nika` (#3457, Part III 17.1).
pub use crate::runtime::{
    Buffering, ByteStream, Stdout, TimedByteStream, bytes, bytes_within, stdout,
};

/// What [`byte_lines`] hands back: a handle a `for` walks, its step
/// `next().await`, as [`Lines`]'s is. The buffer is the process's ([`HELD`]).
pub struct ByteLines<E = LineFailed> {
    /// The longest line a step hands out, without its `\n`
    /// (ADR-byte-lines-v1 D2).
    cap: i64,
    /// The line over its cap the reader is dropping the rest of, across
    /// refills and a step that ran out of time.
    long: Option<Long>,
    /// How long a step waits for its line at most (`io::byte_lines(within:
    /// d)`, ADR-external-waits-v1 D1); none for as long as it takes.
    within: Option<crate::time::Duration>,
    /// When the step under way gives up, from its first wait on.
    deadline: Option<std::time::Instant>,
    fails: std::marker::PhantomData<fn() -> E>,
}

/// A line over its cap as far as the reader has read it: its first `cap`
/// bytes, its length so far and its line.
struct Long {
    head: crate::bytes::Bytes,
    length: i64,
    line: i64,
}

/// What [`Held::take_byte_line`] found.
enum Taken {
    Line(ByteLine),
    TooLong(LineTooLong),
    /// No whole line yet, or nothing left once the input ended.
    More,
}

impl<E: StepFails + From<LineTooLong>> ByteLines<E> {
    fn capped(cap: i64, within: Option<crate::time::Duration>) -> ByteLines<E> {
        if cap < 1 {
            panic!("io::byte_lines: line_cap is {cap}, and a line cap is at least 1");
        }
        ByteLines {
            cap,
            long: None,
            within,
            deadline: None,
            fails: std::marker::PhantomData,
        }
    }

    /// **The next line, as bytes**, pausing while the stream has nothing to
    /// give; `None` at the end of the input. It fails where the input cannot
    /// be read, and with [`LineTooLong`] once a line over its cap has been
    /// read to its end.
    pub async fn next(&mut self) -> Option<Result<ByteLine, E>> {
        if E::TIMED {
            self.deadline = None;
        }
        loop {
            match with_held(|held| held.take_byte_line(self.cap, &mut self.long)) {
                Taken::Line(line) => return Some(Ok(line)),
                Taken::TooLong(long) => return Some(Err(long.into())),
                Taken::More => {}
            }
            if with_held(|held| held.ended) {
                return None;
            }
            if E::TIMED
                && let Some(within) = self.within
                && !Box::pin(ready_by(Some(
                    *self.deadline.get_or_insert_with(|| deadline_of(within)),
                )))
                .await
            {
                return Some(Err(E::timed_out()));
            }
            if let Err(e) = refill().await {
                return Some(Err(e.into()));
            }
        }
    }

    /// Every line, as a list — `Seq::collect`; the first failure ends it.
    pub async fn collect(mut self) -> Result<crate::block::List<ByteLine>, E> {
        let mut out = crate::block::List::new();
        while let Some(line) = self.next().await {
            out.push(line?);
        }
        Ok(out)
    }

    /// The line at a position, or nothing where the stream is shorter than
    /// that — `Seq::nth`.
    pub async fn nth(mut self, at: i64) -> Result<Option<ByteLine>, E> {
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
static HELD: crate::rt::sync::Mutex<Held> = crate::rt::sync::Mutex::new(Held {
    buffer: None,
    filled: 0,
    at: 0,
    ended: false,
    newlines: Newlines::NONE,
    start: 0,
    lines: Some(0),
    counted: 0,
    view: None,
    spare: Vec::new(),
    turn: 0,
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
///
/// **The read goes into the spare buffer, after the rest of the line the
/// buffer ends in**, and the spare becomes the buffer (#4143): nothing the
/// read brought is copied, and a spare that was a buffer before is not
/// zeroed again. The buffer before becomes the next spare once no line of
/// [`byte_lines`] views it any more.
async fn refill() -> Result<(), IoError> {
    out_point();
    crate::rt::stack::rest();
    let (into, from, turn) = with_held(Held::next_buffer);
    match crate::rt::io::stdin_at(into, from, CHUNK).await {
        Err(e) => {
            // The stream is over either way: a reader that kept asking
            // after a failure would loop on it.
            with_held(|held| held.ended = true);
            Err(IoError::of(e, STDIN))
        }
        Ok((into, read)) => {
            with_held(|held| held.read_in(into, from, read, turn));
            Ok(())
        }
    }
}

/// **[`refill`] that waits at most until `deadline`** (ADR-external-waits-v1
/// D1): the wait is a readiness registration on standard input's descriptor
/// with the time left on it, and the chunk is read only once there is
/// something to read, so a wait that runs out leaves no read behind it and
/// the buffer as it was. A descriptor the poller cannot watch (a file,
/// `/dev/null`) is always ready.
#[cfg(feature = "async-io")]
async fn refill_until(deadline: std::time::Instant) -> Result<(), ReadFailed> {
    if !ready_by(Some(deadline)).await {
        return Err(ReadFailed::TimedOut(crate::task::TimedOut));
    }
    refill().await?;
    Ok(())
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
pub struct Lines<K: crate::tether::Pooled = std::sync::Arc<crate::tether::Keep>, E = IoError> {
    /// The buffer is the process's ([`HELD`]), shared with [`read_line`] and
    /// [`read_exact`]; a `Lines` is only the handle a `for` walks.
    _shared: (),
    /// **The pool a `for` over the lines reads into** ([`Lines::in_pool`]),
    /// where its lines are views; none where the lines are walked as values.
    pool: Option<Pool<K>>,
    /// How long a step waits for its line at most (`io::lines(within: d)`,
    /// ADR-external-waits-v1 D1); none for as long as it takes.
    within: Option<crate::time::Duration>,
    /// When the step under way gives up, from its first wait on.
    deadline: Option<std::time::Instant>,
    fails: std::marker::PhantomData<fn() -> E>,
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
/// every test it runs (ADR-testing-v1 D10). Read once.
fn under_test() -> bool {
    static UNDER_TEST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *UNDER_TEST.get_or_init(|| std::env::var_os(crate::fs::TEST_DIR_VAR).is_some())
}

/// What standard input has brought and not yet handed out.
struct Held {
    /// **What the last chunks brought** and what has not been handed out
    /// yet, its first `filled` bytes ([`Held::bytes`]; past them the bytes a
    /// read of before left, kept so that a reused buffer is not zeroed
    /// again). Counted, since the lines of [`byte_lines`] are views of it
    /// (#4143); none before the first read.
    buffer: Option<std::sync::Arc<Vec<u8>>>,
    /// How many bytes of `buffer` are the input's.
    filled: usize,
    /// How far into the held bytes the lines already handed out reach.
    at: usize,
    /// The stream is over: no further chunk is asked for, and what is left in
    /// the held bytes is the last line if it is not empty.
    ended: bool,
    /// The newlines of the held bytes found ahead of `at`; forgotten wherever
    /// they change.
    newlines: Newlines,
    /// Where the held bytes start in the input, a byte offset
    /// (ADR-not-text-v1 D3).
    start: u64,
    /// The lines that ended before `counted`, `None` once a program asked
    /// for none to be counted (D4).
    lines: Option<i64>,
    /// **How far into the held bytes `lines` counts**: a line handed out
    /// from there moves it past its `\n` and counts it, so only what was
    /// taken otherwise ([`read_exact`], a stream) is counted again where the
    /// bytes are dropped (#4143).
    counted: usize,
    /// `buffer` as one [`crate::bytes::Bytes`], which a line is cut from at
    /// a count; made at the first line of a buffer.
    view: Option<crate::bytes::Bytes>,
    /// The buffer the next read goes into.
    spare: Vec<u8>,
    /// Changes wherever the held bytes are replaced, so that a read that
    /// comes back after another changed them appends what it brought.
    turn: u64,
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

impl<E: StepFails> Lines<std::sync::Arc<crate::tether::Keep>, E> {
    /// **The lines read into a pool of `size` buffers and handed out as
    /// views** (ADR-stream-buffers-v1 D1, D3): what a `for` over the lines is
    /// lowered to, `size` the count `--tethers` names for the loop. What
    /// standard input has brought and not handed out yet is the first
    /// buffer's start, and what the loop leaves unread goes back there when
    /// it ends, so [`read_line`] after it finds the next line.
    pub fn in_pool(self, size: i64) -> Self {
        self.pooled(size)
    }

    /// **[`Lines::in_pool`], its buffers counted with one cursor**
    /// (ADR-stream-buffers-v1 D5's second step): where the compiler proved
    /// that the lines held past their turn come free in the order they were
    /// read - a fixed number of names that shift, one task receiving them in
    /// order - a held line takes its place in that order
    /// ([`tether::Cursor::hold`](crate::tether::Cursor::hold)) instead of a
    /// count on its buffer.
    pub fn in_ring(self, size: i64) -> Lines<crate::tether::Cursor, E> {
        self.pooled(size)
    }

    /// **[`Lines::in_pool`], its buffers counted plainly**
    /// (ADR-stream-buffers-v1 D5's third step): where the compiler proved
    /// that the lines held past their turn stay on the thread that reads
    /// them, a held line takes a plain count on its buffer.
    pub fn in_pool_plain(self, size: i64) -> Lines<std::rc::Rc<crate::tether::Keep>, E> {
        self.pooled(size)
    }

    /// The lines read into a pool whose keeps are `K`.
    fn pooled<K: crate::tether::Pooled>(self, size: i64) -> Lines<K, E> {
        let size = usize::try_from(size).unwrap_or(2).max(2);
        let (held, ended, start, lines) = with_held(|held| {
            let start = held.start + held.at as u64;
            let lines = held.lines_at();
            let rest = held.bytes()[held.at..].to_vec();
            held.start = start;
            held.lines = lines;
            held.replace(Vec::new());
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
            within: self.within,
            deadline: None,
            fails: std::marker::PhantomData,
        }
    }
}

impl<K: crate::tether::Pooled, E: StepFails> Lines<K, E> {
    /// **The next line of the pool, as a view** of the chunk it was cut from
    /// ([`Lines::in_pool`]), pausing while the stream has nothing to give.
    /// A line that is not UTF-8 is the step's [`IoError`], as in
    /// [`Lines::next`]; the line endings are the same.
    pub async fn next_line(&mut self) -> Option<Result<Line<'_, K>, E>> {
        if E::TIMED {
            self.deadline = None;
        }
        let pool = self.pool.as_mut()?;
        let (from, to) = loop {
            if let Some(found) = pool.cut() {
                break found;
            }
            if pool.ended {
                return None;
            }
            if E::TIMED
                && let Some(within) = self.within
                && !Box::pin(ready_by(Some(
                    *self.deadline.get_or_insert_with(|| deadline_of(within)),
                )))
                .await
            {
                return Some(Err(E::timed_out()));
            }
            if let Err(e) = pool.refill().await {
                return Some(Err(e.into()));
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
            )
            .into())),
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
    pub async fn next(&mut self) -> Option<Result<crate::block::Text, E>> {
        if E::TIMED {
            self.deadline = None;
        }
        loop {
            if let Some(line) = with_held(Held::take_a_line) {
                return Some(line.map_err(E::from));
            }
            if with_held(|held| held.ended) {
                return None;
            }
            if E::TIMED
                && let Some(within) = self.within
                && !Box::pin(ready_by(Some(
                    *self.deadline.get_or_insert_with(|| deadline_of(within)),
                )))
                .await
            {
                return Some(Err(E::timed_out()));
            }
            if let Err(e) = refill().await {
                return Some(Err(e.into()));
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
    pub async fn collect(mut self) -> Result<crate::block::List<crate::block::Text>, E> {
        let mut out = crate::block::List::new();
        while let Some(line) = self.next().await {
            out.push(line?);
        }
        Ok(out)
    }

    /// The line at a position, or nothing where the stream is shorter than that
    /// — `Seq::nth`. It walks up to that position to answer.
    pub async fn nth(mut self, at: i64) -> Result<Option<crate::block::Text>, E> {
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
    /// The held bytes: what the last chunks brought, the lines already
    /// handed out included.
    #[inline]
    fn bytes(&self) -> &[u8] {
        bytes_of(&self.buffer, self.filled)
    }

    /// The lines that ended before `at`, where they are counted.
    fn lines_at(&self) -> Option<i64> {
        let counted = self.counted.min(self.at);
        self.lines
            .map(|n| n + newlines_in(&self.bytes()[counted..self.at]))
    }

    /// What is handed out dropped and counted, once a buffer, never a line
    /// (ADR-not-text-v1 D3, D4): `start` and `lines` from then on say where
    /// the bytes from `at` on start.
    fn count_dropped(&mut self) {
        self.lines = self.lines_at();
        self.start += self.at as u64;
        self.counted = 0;
    }

    /// **How many of the bytes not handed out yet are known to hold no
    /// newline**, counted from `at`: what a search looked through and found
    /// nothing in. A read keeps those bytes and adds behind them, so the next
    /// search starts after them and a line of many chunks is looked through
    /// once, not again from its start on every read (#4531).
    fn searched(&self) -> usize {
        match self.newlines.bits {
            0 => self.newlines.upto.saturating_sub(self.at),
            _ => 0,
        }
    }

    /// The held bytes replaced by `bytes`, read from the start.
    fn replace(&mut self, bytes: Vec<u8>) {
        self.view = None;
        self.filled = bytes.len();
        self.buffer = Some(std::sync::Arc::new(bytes));
        self.at = 0;
        self.counted = 0;
        self.turn += 1;
        self.newlines.forget();
    }

    /// A chunk appended, or the end where it is empty.
    ///
    /// What has been handed out is dropped before the new bytes go in, so the
    /// buffer is the size of what is *unread* rather than of everything the
    /// stream ever carried - which is what keeps a pipe larger than memory a
    /// program that does not grow (Part III, 17.1). [`refill`] reads into the
    /// spare instead; this is the copy where the held bytes changed while its
    /// read was out.
    fn append(&mut self, chunk: &[u8]) {
        if chunk.is_empty() {
            self.ended = true;
            return;
        }
        self.count_dropped();
        let searched = self.searched();
        self.view = None;
        let (at, filled) = (self.at, self.filled);
        match self.buffer.as_mut().and_then(std::sync::Arc::get_mut) {
            Some(bytes) => {
                bytes.truncate(filled);
                bytes.drain(..at);
                bytes.extend_from_slice(chunk);
                self.filled = bytes.len();
            }
            None => {
                let mut bytes = Vec::with_capacity(filled - at + chunk.len());
                bytes.extend_from_slice(&self.bytes()[at..]);
                bytes.extend_from_slice(chunk);
                self.filled = bytes.len();
                self.buffer = Some(std::sync::Arc::new(bytes));
            }
        }
        self.at = 0;
        self.turn += 1;
        self.newlines.none_before(searched);
    }

    /// **The buffer the next read goes into**: the spare, the rest of the
    /// line the held bytes end in copied to its start; where the read is to
    /// go in it; and what says whether the held bytes changed meanwhile.
    ///
    /// **A rest longer than a chunk is not copied**: the read goes to the
    /// spare's start and is appended to the held bytes, as before #4143, so
    /// a line of many chunks costs a copy of each chunk once, not one of
    /// everything before it on every read.
    fn next_buffer(&mut self) -> (Vec<u8>, usize, Turn) {
        let mut into = std::mem::take(&mut self.spare);
        let rest = &self.bytes()[self.at..];
        let append = rest.len() > CHUNK;
        let from = if append { 0 } else { rest.len() };
        if !append && into.len() >= rest.len() {
            into[..rest.len()].copy_from_slice(rest);
        } else if !append {
            into.clear();
            into.extend_from_slice(rest);
        }
        let turn = Turn {
            turn: self.turn,
            at: self.at,
            append,
        };
        (into, from, turn)
    }

    /// **A read into [`Held::next_buffer`]'s buffer back**: `read` bytes at
    /// `from`, none at the end. The buffer becomes the held bytes, and the
    /// held bytes of before the next spare where no line views them any more.
    /// Where the held bytes changed while the read was out (another task's
    /// read or step), what it brought is appended to them instead.
    fn read_in(&mut self, into: Vec<u8>, from: usize, read: usize, turn: Turn) {
        if read == 0 || turn.append || (turn.turn, turn.at) != (self.turn, self.at) {
            self.append(&into[from..from + read]);
            self.spare = into;
            return;
        }
        self.count_dropped();
        let searched = self.searched();
        self.view = None;
        let before = self.buffer.replace(std::sync::Arc::new(into));
        self.spare = before
            .and_then(|bytes| std::sync::Arc::try_unwrap(bytes).ok())
            .unwrap_or_default();
        self.filled = from + read;
        self.at = 0;
        self.turn += 1;
        self.newlines.none_before(searched);
    }

    /// **The bytes `from..to` of the held ones, as a view** that shares the
    /// buffer at a count: nothing is copied (#4143).
    #[inline]
    fn cut(&mut self, from: usize, to: usize) -> crate::bytes::Bytes {
        let buffer = &self.buffer;
        self.view
            .get_or_insert_with(|| match buffer {
                Some(bytes) => crate::bytes::Bytes::from_arc(bytes.clone()),
                None => crate::bytes::Bytes::new(),
            })
            .cut(from..to)
    }

    /// Past a line of `step` bytes, its `\n` included where `newline`: where
    /// everything before it was counted, it is counted now, and not looked
    /// at again when the bytes are dropped.
    #[inline]
    fn past_line(&mut self, step: usize, newline: bool) {
        let counted = self.counted == self.at;
        self.at += step;
        if counted {
            if newline && let Some(lines) = &mut self.lines {
                *lines += 1;
            }
            self.counted = self.at;
        }
    }

    /// **The next line out of what is held**, where
    /// `runtime/byte_lines.nika` says a line has ended or is over its `cap`:
    /// the one primitive of [`byte_lines`] (ADR-platform-layer-v1 D2). The
    /// line is a view of the buffer (#4143). The reader moves past the line
    /// and its `\n`, which it counts. **A line over its cap** keeps its first
    /// `cap` bytes in `long` and drops the rest as it is read, which holds no
    /// newline and so changes no count, until the line ends
    /// (ADR-byte-lines-v1 D2, D3). Those first bytes are a view too, so the
    /// buffer the line filled is not held twice, and the next read goes into
    /// another (#4531).
    fn take_byte_line(&mut self, cap: i64, long: &mut Option<Long>) -> Taken {
        let at = self.at;
        if at == 0 || long.is_some() {
            return self.take_after_a_read(cap, long);
        }
        // A read moves the rest of a line to the start of the held bytes, so
        // nothing of this one was searched before.
        let rest = &self.bytes()[at..];
        let cut = crate::runtime::byte_lines::byte_line_cut(rest, 0, self.ended, cap);
        self.take_cut(cut, cap, long)
    }

    /// **[`Held::take_byte_line`] once a read**, for the line at the start of
    /// the held bytes, which is searched from where the search before the
    /// read stopped (#4531), and for the rest of a line over its cap. Its own
    /// function, so that the other lines of a buffer pay nothing for either.
    #[inline(never)]
    fn take_after_a_read(&mut self, cap: i64, long: &mut Option<Long>) -> Taken {
        let at = self.at;
        let searched = self.searched() as i64;
        let rest = &self.bytes()[at..];
        let left = rest.len() as i64;
        let cut = crate::runtime::byte_lines::byte_line_cut(rest, searched, self.ended, cap);
        let Some(going) = long else {
            return self.take_cut(cut, cap, long);
        };
        // The rest of a line over its cap: up to its `\n`, or all that is
        // held, which the input's end ends.
        let newline = match cut {
            Some((len, step, true, _)) => Some((len, step)),
            _ => None,
        };
        let (len, step) = newline.unwrap_or((left, left));
        going.length += len;
        self.at += step as usize;
        if newline.is_none() && !self.ended {
            return Taken::More;
        }
        let Some(going) = long.take() else {
            return Taken::More;
        };
        Taken::TooLong(LineTooLong::Line(LongLine {
            head: going.head,
            length: going.length,
            ended: newline.is_some(),
            line: going.line,
        }))
    }

    /// What `byte_line_cut` said of the line at `at`, taken out of the held
    /// bytes.
    #[inline(always)]
    fn take_cut(
        &mut self,
        cut: Option<(i64, i64, bool, bool)>,
        cap: i64,
        long: &mut Option<Long>,
    ) -> Taken {
        let at = self.at;
        let Some((len, step, newline, over)) = cut else {
            // No newline in all that is held: the search after the next read
            // starts behind it.
            self.newlines.none_before(self.filled);
            return Taken::More;
        };
        if over {
            return self.take_over_cap(cap, len, step, newline, long);
        }
        let bytes = self.cut(at, at + len as usize);
        self.past_line(step as usize, newline);
        Taken::Line(ByteLine {
            bytes,
            ended: newline,
        })
    }

    /// **A line found over its `cap`** ([`Held::take_byte_line`]): its record
    /// where it has ended, else its first `cap` bytes kept in `long`. Its own
    /// function, so that a line within its cap pays nothing for it.
    #[cold]
    fn take_over_cap(
        &mut self,
        cap: i64,
        len: i64,
        step: i64,
        newline: bool,
        long: &mut Option<Long>,
    ) -> Taken {
        let at = self.at;
        // Its line is counted before anything of it is dropped.
        let line = self.lines_at().map_or(0, |n| n + 1);
        let head = self.cut(at, at + cap as usize);
        self.at += step as usize;
        if newline || self.ended {
            return Taken::TooLong(LineTooLong::Line(LongLine {
                head,
                length: len,
                ended: newline,
                line,
            }));
        }
        *long = Some(Long {
            head,
            length: len,
            line,
        });
        Taken::More
    }

    /// The next `want` bytes, where that many are held.
    /// All that is held and not handed out yet.
    #[cfg(feature = "async-io")]
    fn take_rest(&mut self) -> Vec<u8> {
        let rest = self.bytes()[self.at..].to_vec();
        self.at = self.filled;
        rest
    }

    fn take_exact(&mut self, want: usize) -> Option<Vec<u8>> {
        let rest = &self.bytes()[self.at..];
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
        let held = bytes_of(&self.buffer, self.filled);
        let rest = &held[self.at..];
        // The newlines found a block at a time, never a loop over the bytes.
        let (line, step, newline) = match self.newlines.find(held, self.at) {
            Some(end) => (&rest[..end - self.at], end - self.at + 1, true),
            None if self.ended && !rest.is_empty() => (rest, rest.len(), false),
            None => return None,
        };
        let line = match line.strip_suffix(b"\r") {
            Some(shorter) => shorter,
            None => line,
        };
        let text = crate::block::Text::from_utf8(crate::block::List::from(line));
        let text = text.map_err(|_| {
            let counted = self.counted.min(self.at);
            BadText::in_stream(
                &held[counted..],
                self.at - counted,
                self.at - counted + line.len(),
                self.start + counted as u64,
                self.lines,
            )
        });
        // Past the line whether it is text or not: a bad line is consumed
        // before its `NotText` goes out, so the next step starts at the next
        // line (Part III 17.1; `\n` is never inside a UTF-8 character).
        self.past_line(step, newline);
        Some(text)
    }
}

/// **What [`Held::next_buffer`] saw**: the held bytes' turn and how far
/// they were handed out, which [`Held::read_in`] finds again where nothing
/// changed them while the read was out; and whether the read is appended.
#[derive(Clone, Copy)]
struct Turn {
    turn: u64,
    at: usize,
    append: bool,
}

/// The first `filled` bytes of a buffer, none where there is none yet.
fn bytes_of(buffer: &Option<std::sync::Arc<Vec<u8>>>, filled: usize) -> &[u8] {
    match buffer {
        Some(bytes) => &bytes[..filled],
        None => &[],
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

impl<K: crate::tether::Pooled, E> Drop for Lines<K, E> {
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
            back.extend_from_slice(&held.bytes()[held.at..]);
            held.replace(back);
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
    /// Whether it reads standard input, whose descriptor a read with a
    /// deadline waits on (ADR-external-waits-v1 D1); a file is always ready.
    #[cfg_attr(not(feature = "async-io"), allow(dead_code))]
    stdin: bool,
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
            let rest = &held.bytes()[held.at..];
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
            stdin: true,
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
            stdin: false,
        })
    }

    /// The reader a Rust program hands to a `@stream` entry of a library
    /// written in Nikaia (ADR-platform-layer-v1): the host's value, handed
    /// through.
    #[doc(hidden)]
    pub fn over(reader: impl std::io::Read + Send + 'static) -> Stream {
        Stream {
            source: Box::new(reader),
            shown: "a reader".to_owned(),
            stdin: false,
        }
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

    /// **`stream.read(into; within: d)`** (ADR-external-waits-v1 D1, D4):
    /// [`Stream::read`], or [`crate::task::TimedOut`] once `d` has passed and
    /// standard input had nothing to read. What the shared buffer holds comes
    /// back at once; the wait is a poll on the descriptor, and the read is
    /// made only once it is ready, so a wait that runs out reads nothing.
    pub fn read_within(
        &mut self,
        into: &mut [u8],
        within: crate::time::Duration,
    ) -> Result<i64, ReadFailed> {
        let waits = self.stdin
            && !into.is_empty()
            && with_held(|held| held.at == held.filled && !held.ended);
        if waits {
            out_point();
            if !stdin_ready(within).map_err(|e| IoError::of(e, &self.shown))? {
                return Err(ReadFailed::TimedOut(crate::task::TimedOut));
            }
        }
        Ok(self.read(into)?)
    }
}

/// **A reader that is lent reads as it does itself**: a walk takes its reader
/// by value, and a program keeps the one it hands to a grammar
/// (ADR-platform-layer-v1; Nikaia has no `impl` for a lent type).
impl<R: crate::parser_runtime::Source> crate::parser_runtime::Source for &mut R {
    fn read(&mut self, into: &mut [u8]) -> Result<i64, Box<dyn std::error::Error>> {
        (**self).read(into)
    }

    fn waits() -> bool {
        R::waits()
    }
}

/// The same for a reader whose reads wait.
impl<R: crate::parser_runtime::AsyncSource> crate::parser_runtime::AsyncSource for &mut R {
    async fn read(
        &mut self,
        into: &mut crate::block::List<u8>,
    ) -> Result<i64, Box<dyn std::error::Error>> {
        (**self).read(into).await
    }
}

/// Whether standard input has something to read (or its end) within `limit`:
/// one poll on its descriptor (ADR-external-waits-v1 D1). A descriptor the
/// poller cannot watch (a file, `/dev/null`) is always ready.
#[cfg(feature = "async-io")]
fn stdin_ready(limit: std::time::Duration) -> std::io::Result<bool> {
    use std::os::fd::AsFd;
    let poller = polled::Poller::new()?;
    let fd = std::io::stdin().as_fd().try_clone_to_owned()?;
    if poller.add(fd, polled::Event::readable(0)).is_err() {
        return Ok(true);
    }
    let mut events = polled::Events::new();
    let deadline = std::time::Instant::now() + limit;
    loop {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        match poller.wait(&mut events, Some(left)) {
            Ok(0) if left.is_zero() => return Ok(false),
            Ok(0) => continue,
            Ok(_) => return Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}

/// Without a poller standard input is always ready, as [`ready_by`] says.
#[cfg(not(feature = "async-io"))]
fn stdin_ready(_limit: std::time::Duration) -> std::io::Result<bool> {
    Ok(true)
}

/// The platform read a `@stream` grammar entry reads a stream through
/// (ADR-grammar-typed-read-v2 D7).
impl std::io::Read for Stream {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        self.source.read(into)
    }
}
