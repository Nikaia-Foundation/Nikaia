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

/// **Standard output's buffer**
/// ([ADR-output-buffering-v1](../../../docs/specification/adr/adr-output-buffering-v1.md)
/// D5): one per process, 8 KiB, under the lock that orders the writes. A
/// process-wide value, so it is the runtime's and not Nikaia's (ADR-281 D32:
/// the language has no global mutable data); the API over it, `io::stdout()`
/// and `io::Buffering`, is Nikaia (`runtime/stdout.nika`).
struct Out {
    /// What was written and not yet emptied.
    bytes: Vec<u8>,
    /// `Some(true)` by line, `Some(false)` by block; `None` is `Auto` not yet
    /// decided, which the first write decides (D1).
    line: Option<bool>,
    /// Standard output's descriptor, a copy of it taken at the first write
    /// so that a write is one system call and not Rust's line writer's.
    file: Option<std::fs::File>,
    /// A failure at a point that is no call of the program, thrown by the
    /// next `print`, `println` or `flush` (D6).
    kept: Option<std::io::Error>,
}

/// How much the buffer holds before it is emptied (D5: not part of the
/// contract).
const OUT_SIZE: usize = 8192;

static OUT: std::sync::Mutex<Out> = std::sync::Mutex::new(Out {
    bytes: Vec::new(),
    line: None,
    file: None,
    kept: None,
});

/// Whether the buffer holds anything: what a point of D3 reads before it
/// takes the lock, so a point with nothing to empty costs a test.
static OUT_HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The buffer's lock, poison ignored: a print that panicked left bytes, not a
/// broken invariant.
fn out_lock() -> std::sync::MutexGuard<'static, Out> {
    OUT.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Out {
    /// The descriptor, taken at the first write; `Auto` decided then (D1).
    fn file(&mut self) -> std::io::Result<&mut std::fs::File> {
        use std::io::IsTerminal;
        use std::os::fd::AsFd;
        if self.file.is_none() {
            let out = std::io::stdout();
            if self.line.is_none() {
                self.line = Some(crate::runtime::line_buffered(
                    &crate::runtime::Buffering::Auto,
                    out.is_terminal(),
                ));
            }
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

    /// Whether lines are emptied as they end; `Auto` decided where undecided.
    fn by_line(&mut self) -> bool {
        match self.line {
            Some(line) => line,
            None => {
                use std::io::IsTerminal;
                let line = crate::runtime::line_buffered(
                    &crate::runtime::Buffering::Auto,
                    std::io::stdout().is_terminal(),
                );
                self.line = Some(line);
                line
            }
        }
    }

    /// Everything held, written; empty afterwards whether or not it failed,
    /// so a failure is thrown once and not again at every point.
    fn empty(&mut self) -> std::io::Result<()> {
        if self.bytes.is_empty() {
            return Ok(());
        }
        // Taken out and put back, so the buffer keeps its memory.
        let mut bytes = std::mem::take(&mut self.bytes);
        let wrote = match self.file() {
            Ok(file) => std::io::Write::write_all(file, &bytes),
            Err(e) => Err(e),
        };
        bytes.clear();
        self.bytes = bytes;
        OUT_HELD.store(false, std::sync::atomic::Ordering::Relaxed);
        wrote
    }
}

/// One print to standard output: the text formatted first, outside the lock,
/// into the thread's staging memory (a `Display` that prints then prints before it,
/// and the lock is held only for the copy), then appended to the buffer.
fn out_written(args: std::fmt::Arguments<'_>, newline: bool) -> Result<(), IoError> {
    // The thread's staging memory is taken out for this print, so a Display
    // that prints itself takes an empty one, and put back after, emptied: no
    // memory is cleared or asked for per print once the first has grown it.
    let mut text = STAGE.try_with(std::cell::Cell::take).unwrap_or_default();
    text.clear();
    let formatted = std::fmt::Write::write_fmt(&mut Staged(&mut text), args);
    let result = match formatted {
        Ok(()) => out_append(&text, newline),
        Err(_) => Err(print_error(
            std::io::Error::other("formatter error"),
            STDOUT,
        )),
    };
    if text.capacity() <= STAGE_KEPT {
        let _ = STAGE.try_with(|stage| stage.set(text));
    }
    result
}

/// The most staging memory a thread keeps between prints; a longer print's is
/// given back.
const STAGE_KEPT: usize = 64 * 1024;

thread_local! {
    /// A print's text, formatted before the buffer's lock is taken; the memory
    /// stays with the thread between prints.
    static STAGE: std::cell::Cell<Vec<u8>> = const { std::cell::Cell::new(Vec::new()) };
}

/// The staging memory as the formatter's target.
struct Staged<'a>(&'a mut Vec<u8>);

impl std::fmt::Write for Staged<'_> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0.extend_from_slice(text.as_bytes());
        Ok(())
    }
}

/// The bytes of one print, then the line end where asked, appended under the
/// buffer's lock; by line, emptied where a line ended. A failure kept from a
/// point (D6) is thrown here first. The common case (it fits, the buffer has
/// its memory) is one copy in this function, no call further down: a dev
/// build compiles `std` unoptimized (ADR-002), where each call costs.
fn out_append(data: &[u8], newline: bool) -> Result<(), IoError> {
    let mut out = out_lock();
    let held = out.bytes.len() + data.len() + usize::from(newline);
    let wrote = match out.kept.is_none() && held < OUT_SIZE && out.bytes.capacity() != 0 {
        true => {
            out.bytes.extend_from_slice(data);
            if newline {
                out.bytes.push(b'\n');
            }
            Ok(())
        }
        false => out.append(data, newline),
    };
    let wrote = match (wrote, out.line) {
        (Ok(()), Some(false)) => Ok(()),
        (Ok(()), _) if out.by_line() && (newline || data.contains(&b'\n')) => out.empty(),
        (wrote, _) => wrote,
    };
    if !out.bytes.is_empty() {
        OUT_HELD.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    wrote.map_err(|error| print_error(error, STDOUT))
}

impl Out {
    /// [`out_append`] past its common case: a kept failure, a full buffer, the
    /// first write.
    fn append(&mut self, data: &[u8], newline: bool) -> std::io::Result<()> {
        if let Some(kept) = self.kept.take() {
            return Err(kept);
        }
        self.push(data)?;
        if newline {
            self.push(b"\n")?;
        }
        Ok(())
    }

    /// Bytes into the buffer, emptied when full; a piece as large as the
    /// buffer goes to the descriptor at once.
    fn push(&mut self, data: &[u8]) -> std::io::Result<()> {
        if self.bytes.len() + data.len() > OUT_SIZE {
            self.empty()?;
        }
        if data.len() >= OUT_SIZE {
            return std::io::Write::write_all(self.file()?, data);
        }
        if self.bytes.capacity() == 0 {
            self.bytes.reserve_exact(OUT_SIZE);
        }
        self.bytes.extend_from_slice(data);
        Ok(())
    }
}

/// **A point of D3 that is no call of the program**: a thread about to park,
/// a blocking read of standard input, a child about to start, standard error
/// about to be written, a panic. What is held is written; a failure is kept
/// for the next `print`, `println` or `flush` (D6). With nothing held it costs
/// a test.
pub(crate) fn out_point() {
    if !OUT_HELD.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    let mut out = out_lock();
    if let Err(e) = out.empty() {
        out.kept = Some(e);
    }
}

/// **`io::stdout().flush()`** (D2): what is held, written now; a failure
/// kept from a point is thrown first. The platform write under the Nikaia
/// method (`runtime/stdout.nika`, ADR-platform-layer-v1).
pub fn out_flush() -> Result<(), IoError> {
    let mut out = out_lock();
    let wrote = match out.kept.take() {
        Some(kept) => Err(kept),
        None => out.empty(),
    };
    wrote.map_err(|error| print_error(error, STDOUT))
}

/// **The mode `io::stdout().buffering(mode)` sets** (D1): `Some(true)` by
/// line, `Some(false)` by block, `None` for `Auto`, which the next write
/// decides; stored, nothing more. What a mode means and that the buffer is
/// emptied first are the Nikaia method's (`runtime/stdout.nika`).
pub fn out_set(line: Option<bool>) {
    out_lock().line = line;
}

/// **The end of the program** (D3.5): what is held, written, as a step of
/// the runtime's end path (`rt::Started::finish`), not a `Drop` (ADR-348 D2).
/// A failure there, or one kept and not yet thrown, ends the program as an
/// `io::IoError` leaving `main` does (D6).
pub fn out_ended() {
    let mut out = out_lock();
    let wrote = match out.kept.take() {
        Some(kept) => Err(kept),
        None => out.empty(),
    };
    drop(out);
    if let Err(error) = wrote {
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
) -> Lines<std::sync::Arc<crate::tether::Keep>, crate::net::ReadFailed> {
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
/// [`IoError`] for the walks without a deadline, [`crate::net::ReadFailed`]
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
        IoError::of(std::io::ErrorKind::TimedOut.into(), STDIN)
    }
}

#[cfg(feature = "async-io")]
impl StepFails for crate::net::ReadFailed {
    const TIMED: bool = true;

    fn timed_out() -> Self {
        crate::net::ReadFailed::TimedOut(crate::task::TimedOut)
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
) -> Result<Option<crate::block::Text>, crate::net::ReadFailed> {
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
) -> Result<crate::bytes::Bytes, crate::net::ReadFailed> {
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
) -> Result<crate::block::List<u8>, crate::net::ReadFailed> {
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
) -> Result<crate::block::Text, crate::net::ReadFailed> {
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
    ByteLines {
        _shared: (),
        within: None,
        deadline: None,
        fails: std::marker::PhantomData,
    }
}

/// **`io::byte_lines(within: d)`** (ADR-external-waits-v1 D1, D2):
/// [`byte_lines`], each step waiting at most `d` for its line, and throwing
/// [`crate::task::TimedOut`] after it, which resumes as in [`lines_within`].
#[cfg(feature = "async-io")]
pub async fn byte_lines_within(within: crate::time::Duration) -> ByteLines<crate::net::ReadFailed> {
    ByteLines {
        _shared: (),
        within: Some(within),
        deadline: None,
        fails: std::marker::PhantomData,
    }
}

/// **`io::bytes(within: d)`** (ADR-external-waits-v1 D1, D2): standard
/// input in chunks as [`bytes`] hands them out, each step waiting at most `d`
/// for its chunk through [`Stream::read_within`] and throwing
/// [`crate::task::TimedOut`] after it, which resumes: nothing was read, and
/// the next step reads on.
#[cfg(feature = "async-io")]
pub fn bytes_within(within: crate::time::Duration) -> TimedBytes {
    TimedBytes {
        stream: Stream::stdin(),
        within,
    }
}

/// What [`bytes_within`] hands back: an `Iterator` over the chunks, as
/// [`ByteStream`] is.
#[cfg(feature = "async-io")]
pub struct TimedBytes {
    stream: Stream,
    within: crate::time::Duration,
}

#[cfg(feature = "async-io")]
impl Iterator for TimedBytes {
    type Item = Result<crate::bytes::Bytes, crate::net::ReadFailed>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut buf = vec![0_u8; CHUNK];
        match self.stream.read_within(&mut buf, self.within) {
            Err(e) => Some(Err(e)),
            Ok(0) => None,
            Ok(n) => {
                buf.truncate(usize::try_from(n).unwrap_or(0));
                Some(Ok(buf.into()))
            }
        }
    }
}

/// `io::bytes()`, standard input in chunks as they arrive, and the
/// `ByteStream` it hands back: written in Nikaia over [`Stream::stdin`],
/// `runtime/bytes.nika` (#3457, Part III 17.1).
pub use crate::runtime::{Buffering, ByteStream, Stdout, bytes, stdout};

/// What [`byte_lines`] hands back: a handle a `for` walks, its step
/// `next().await`, as [`Lines`]'s is. The buffer is the process's ([`HELD`]).
pub struct ByteLines<E = IoError> {
    _shared: (),
    /// How long a step waits for its line at most (`io::byte_lines(within:
    /// d)`, ADR-external-waits-v1 D1); none for as long as it takes.
    within: Option<crate::time::Duration>,
    /// When the step under way gives up, from its first wait on.
    deadline: Option<std::time::Instant>,
    fails: std::marker::PhantomData<fn() -> E>,
}

impl<E: StepFails> ByteLines<E> {
    /// **The next line, as bytes**, pausing while the stream has nothing to
    /// give; `None` at the end of the input. It fails only where the input
    /// cannot be read.
    pub async fn next(&mut self) -> Option<Result<crate::bytes::Bytes, E>> {
        if E::TIMED {
            self.deadline = None;
        }
        loop {
            if let Some(line) = with_held(Held::take_bytes_line) {
                return Some(Ok(line.into()));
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
    pub async fn collect(mut self) -> Result<crate::block::List<crate::bytes::Bytes>, E> {
        let mut out = crate::block::List::new();
        while let Some(line) = self.next().await {
            out.push(line?);
        }
        Ok(out)
    }

    /// The line at a position, or nothing where the stream is shorter than
    /// that — `Seq::nth`.
    pub async fn nth(mut self, at: i64) -> Result<Option<crate::bytes::Bytes>, E> {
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

/// **[`refill`] that waits at most until `deadline`** (ADR-external-waits-v1
/// D1): the wait is a readiness registration on standard input's descriptor
/// with the time left on it, and the chunk is read only once there is
/// something to read, so a wait that runs out leaves no read behind it and
/// the buffer as it was. A descriptor the poller cannot watch (a file,
/// `/dev/null`) is always ready.
#[cfg(feature = "async-io")]
async fn refill_until(deadline: std::time::Instant) -> Result<(), crate::net::ReadFailed> {
    if !ready_by(Some(deadline)).await {
        return Err(crate::net::ReadFailed::TimedOut(crate::task::TimedOut));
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
    /// All that is held and not handed out yet.
    #[cfg(feature = "async-io")]
    fn take_rest(&mut self) -> Vec<u8> {
        let rest = self.held[self.at..].to_vec();
        self.at = self.held.len();
        rest
    }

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
    #[cfg(feature = "async-io")]
    pub fn read_within(
        &mut self,
        into: &mut [u8],
        within: crate::time::Duration,
    ) -> Result<i64, crate::net::ReadFailed> {
        let waits = self.stdin
            && !into.is_empty()
            && with_held(|held| held.at == held.held.len() && !held.ended);
        if waits {
            out_point();
            if !stdin_ready(within).map_err(|e| IoError::of(e, &self.shown))? {
                return Err(crate::net::ReadFailed::TimedOut(crate::task::TimedOut));
            }
        }
        Ok(self.read(into)?)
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

/// The platform read a `@stream` grammar entry reads a stream through
/// (ADR-grammar-typed-read-v2 D7).
impl std::io::Read for Stream {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        self.source.read(into)
    }
}
