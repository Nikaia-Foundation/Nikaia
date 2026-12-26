//! **Bytes checked as UTF-8 once, and text from then on.**
//!
//! A [`CheckedText`] owns bytes that were validated when it was made, an
//! [`OnDemand`] holds bytes (a mapping, say) that are validated the first time
//! they are read as text, and a [`CheckedRun`] holds bytes of which a stretch
//! was validated (a stream's buffer, say). Each hands them out as `&str` from
//! then on without checking them again - which is the point: a 13 GB mapping
//! is validated once, not per view. A large input is checked in chunks on
//! threads of its own (feature `threads`), cut only where a character begins;
//! the thread functions are looked up when such an input first comes, so a
//! program that checks only small texts never binds them.
//!
//! Every `unsafe` in this crate, and the argument for it, is listed in
//! `README.md`.

#![deny(unsafe_op_in_unsafe_fn)]

use std::ops::Deref;

/// Bytes that are UTF-8, checked once.
pub struct CheckedText<B: AsRef<[u8]>> {
    bytes: B,
}

impl<B: AsRef<[u8]>> CheckedText<B> {
    /// Check `bytes`, or say at which byte they stop being text.
    pub fn check(bytes: B) -> Result<Self, usize> {
        validate(bytes.as_ref())?;
        Ok(CheckedText { bytes })
    }

    /// The text.
    pub fn as_str(&self) -> &str {
        // SAFETY: `check` validated these bytes as UTF-8 before this value
        // existed, and `B` is only ever reached through `&self` - nothing here
        // hands out a way to change them.
        unsafe { std::str::from_utf8_unchecked(self.bytes.as_ref()) }
    }

    /// The bytes, as they were checked.
    pub fn into_inner(self) -> B {
        self.bytes
    }
}

impl CheckedText<Vec<u8>> {
    /// The checked bytes as a `String`, without checking them again.
    pub fn into_string(self) -> String {
        // SAFETY: validated in `check`, and owned here since.
        unsafe { String::from_utf8_unchecked(self.bytes) }
    }
}

impl<'a> CheckedText<&'a [u8]> {
    /// The checked bytes as text for as long as they are borrowed, without
    /// checking them again.
    pub fn into_str(self) -> &'a str {
        // SAFETY: validated in `check`; the bytes are borrowed shared for
        // `'a`, so nothing changes them while the text is read.
        unsafe { std::str::from_utf8_unchecked(self.bytes) }
    }
}

impl<B: AsRef<[u8]>> Deref for CheckedText<B> {
    type Target = str;
    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl<B: AsRef<[u8]>> AsRef<str> for CheckedText<B> {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// The mapping [`map`] hands back (feature `map`).
#[cfg(feature = "map")]
pub use memmap2::Mmap;

/// **A file's contents, mapped and not checked** (feature `map`).
///
/// The pages are bytes until something reads them as text: [`OnDemand`] over
/// them checks the whole mapping the first time its text is asked for. A
/// zero-length file cannot be mapped and is the caller's to handle.
///
/// The one caveat every memory map has holds here too, and is accepted rather
/// than hidden: another process that truncates or rewrites the file while it is
/// mapped changes what this value reads. `README.md` says so in full.
#[cfg(feature = "map")]
pub fn map(file: &std::fs::File) -> std::io::Result<memmap2::Mmap> {
    // SAFETY: a private, read-only mapping. The type system cannot rule out
    // another process changing the file underneath it, which is the documented
    // caveat of every memory map (README.md).
    unsafe { memmap2::Mmap::map(file) }
}

/// **Bytes that are checked as UTF-8 the first time they are read as text**,
/// and never again.
///
/// The bytes are reachable as bytes at once and without a check; [`text`]
/// checks all of them on its first call (in chunks across the pool, as
/// [`CheckedText::check`] does) and hands back the same view on every later
/// one, or the same first bad byte.
///
/// [`text`]: OnDemand::text
pub struct OnDemand<B: AsRef<[u8]>> {
    bytes: B,
    checked: std::sync::OnceLock<Result<(), usize>>,
}

impl<B: AsRef<[u8]>> OnDemand<B> {
    /// The bytes, not yet checked.
    pub fn new(bytes: B) -> Self {
        OnDemand {
            bytes,
            checked: std::sync::OnceLock::new(),
        }
    }

    /// The bytes, as they are.
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_ref()
    }

    /// The bytes as text, checked on the first call only; `Err(at)` is the
    /// first byte where they stop being text.
    pub fn text(&self) -> Result<&str, usize> {
        let bytes = self.bytes.as_ref();
        (*self.checked.get_or_init(|| validate(bytes)))?;
        // SAFETY: `checked` holds `Ok` only once `validate` accepted these
        // bytes, and `B` is only ever reached through `&self` - nothing here
        // hands out a way to change them.
        Ok(unsafe { std::str::from_utf8_unchecked(bytes) })
    }

    /// Whether [`text`](Self::text) has checked the bytes yet.
    pub fn is_checked(&self) -> bool {
        self.checked.get().is_some()
    }
}

/// **Bytes of which one stretch is known to be UTF-8**, checked once, and
/// text cut out of that stretch without checking it again.
///
/// Where [`CheckedText`] checks all of its bytes and refuses them whole, a
/// buffer read piece by piece - a stream's chunk, which may end inside a
/// character or hold a byte that is not text further on - is text only in
/// part. [`check`](Self::check) checks a range of it once, and the stretch it
/// records is the longest run of text from the range's start; any range inside
/// that stretch that begins and ends where a character does is handed out by
/// [`text`](Self::text) as `&str`, for two boundary tests and no check.
/// Reaching the bytes mutably ([`get_mut`](Self::get_mut)) forgets the stretch.
pub struct CheckedRun<B: AsRef<[u8]>> {
    bytes: B,
    /// `bytes[from..to]` is UTF-8 ...
    from: usize,
    to: usize,
    /// ... while the bytes are where and as long as they were when checked:
    /// their address then, 0 where nothing is checked (no slice starts at
    /// address 0), and their length. A `B` whose `as_ref` hands back other
    /// bytes than it did has nothing checked.
    at: usize,
    len: usize,
}

impl<B: AsRef<[u8]>> CheckedRun<B> {
    /// The bytes, with nothing of them checked yet.
    pub fn new(bytes: B) -> Self {
        CheckedRun {
            bytes,
            from: 0,
            to: 0,
            at: 0,
            len: 0,
        }
    }

    /// The bytes, as they are.
    pub fn bytes(&self) -> &[u8] {
        self.bytes.as_ref()
    }

    /// The bytes' owner, to read.
    pub fn get_ref(&self) -> &B {
        &self.bytes
    }

    /// **Check the bytes of `range`**: the checked stretch becomes the
    /// longest run of text that begins at its start, and its end is handed
    /// back - the range's end where all of it is text, else the first byte of
    /// the first sequence that is not, or of one the range's end cuts short.
    /// A range reaching past the bytes ends where they do.
    pub fn check(&mut self, range: std::ops::Range<usize>) -> usize {
        let bytes = self.bytes.as_ref();
        let end = range.end.min(bytes.len());
        let start = range.start.min(end);
        let valid = match validate(&bytes[start..end]) {
            Ok(()) => end - start,
            Err(up_to) => up_to,
        };
        self.from = start;
        self.to = start + valid;
        self.at = bytes.as_ptr() as usize;
        self.len = bytes.len();
        self.to
    }

    /// The checked stretch, as the range of its bytes; `None` before the
    /// first check and after [`get_mut`](Self::get_mut). It is what the last
    /// check recorded: a `B` whose `as_ref` hands out other bytes than it was
    /// checked with has no text all the same.
    pub fn checked(&self) -> Option<std::ops::Range<usize>> {
        (self.at != 0).then_some(self.from..self.to)
    }

    /// **The text of `range`**, where it lies in the checked stretch and
    /// begins and ends where a character does; `None` otherwise.
    pub fn text(&self, range: std::ops::Range<usize>) -> Option<&str> {
        let bytes = self.bytes.as_ref();
        if bytes.as_ptr() as usize != self.at
            || bytes.len() != self.len
            || range.start < self.from
            || range.end > self.to
            || range.start > range.end
        {
            return None;
        }
        // Inside text, a character begins at every byte that does not
        // continue one, and at the stretch's end.
        let begins = |at: usize| at == self.to || (bytes[at] as i8) >= -0x40;
        if !begins(range.start) || !begins(range.end) {
            return None;
        }
        // SAFETY: `check` validated `bytes[from..to]` as UTF-8 at this
        // address and length, and since then `B` was reached only through
        // `&self` (`get_mut` forgets the stretch first). Without interior
        // mutability, which `&[u8]` rules out, the bytes behind an unchanged
        // address and length are the ones checked; `range` lies inside them
        // and begins and ends where a character does.
        Some(unsafe { std::str::from_utf8_unchecked(&bytes[range]) })
    }

    /// The bytes' owner, to change: the checked stretch is forgotten, and
    /// nothing is text until it is checked again.
    pub fn get_mut(&mut self) -> &mut B {
        self.at = 0;
        &mut self.bytes
    }

    /// The bytes' owner, as it is.
    pub fn into_inner(self) -> B {
        self.bytes
    }
}

/// Below this, starting threads costs more than the check does.
pub const CHUNKED_ABOVE: usize = 1 << 20;

fn threads() -> usize {
    #[cfg(feature = "threads")]
    {
        lazy_threads::count()
    }
    #[cfg(not(feature = "threads"))]
    {
        1
    }
}

/// UTF-8 or the first byte where it stops being so - the same answer a serial
/// check gives, found in chunks.
fn validate(bytes: &[u8]) -> Result<(), usize> {
    if bytes.len() < CHUNKED_ABOVE || threads() < 2 {
        return piece(bytes);
    }
    let cuts = char_boundaries(bytes, threads());
    chunks(bytes, &cuts)
}

/// One piece checked: UTF-8, or the offset of the first byte that is not.
///
/// With `simd`, `simdutf8`'s fast check answers the common case - the bytes
/// are text - and only a piece that fails is checked again by its `compat`
/// half, which finds the offset the standard library would. Both halves give
/// the standard library's verdict; the tests hold them to it.
fn piece(bytes: &[u8]) -> Result<(), usize> {
    #[cfg(feature = "simd")]
    {
        if simdutf8::basic::from_utf8(bytes).is_ok() {
            return Ok(());
        }
        simdutf8::compat::from_utf8(bytes)
            .map(|_| ())
            .map_err(|e| e.valid_up_to())
    }
    #[cfg(not(feature = "simd"))]
    {
        std::str::from_utf8(bytes)
            .map(|_| ())
            .map_err(|e| e.valid_up_to())
    }
}

#[cfg(feature = "threads")]
fn chunks(bytes: &[u8], cuts: &[usize]) -> Result<(), usize> {
    lazy_threads::each(bytes, cuts)
}

#[cfg(not(feature = "threads"))]
fn chunks(bytes: &[u8], cuts: &[usize]) -> Result<(), usize> {
    cuts.windows(2)
        .filter_map(|w| piece(&bytes[w[0]..w[1]]).err().map(|at| w[0] + at))
        .min()
        .map_or(Ok(()), Err)
}

/// Threads whose functions are looked up the first time a large input is
/// checked, never bound when the program starts (feature `threads`).
///
/// A function a program imports is bound by the loader before `main` runs
/// (full RELRO binds every import at start), so a program that only ever
/// checks small texts would pay for `pthread_create` and the core count it
/// never calls. Here they are found with `dlsym` on first use: the start
/// pays nothing, and the check that runs in parallel pays its own lookup.
/// One platform call each, no decision in them (ADR-platform-layer-v1): a
/// lookup or a thread start that fails leaves its chunk to the calling
/// thread, which gives the same answer.
#[cfg(feature = "threads")]
mod lazy_threads {
    use std::ffi::{c_char, c_int, c_void};
    use std::sync::OnceLock;

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    unsafe extern "C" {
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    /// Every loaded object, in load order: `RTLD_DEFAULT`.
    #[cfg(target_os = "linux")]
    const DEFAULT: *mut c_void = std::ptr::null_mut();
    #[cfg(target_os = "macos")]
    const DEFAULT: *mut c_void = -2isize as *mut c_void;

    type Work = extern "C" fn(*mut c_void) -> *mut c_void;
    type Create = unsafe extern "C" fn(*mut usize, *const c_void, Work, *mut c_void) -> c_int;
    type Join = unsafe extern "C" fn(usize, *mut *mut c_void) -> c_int;

    #[derive(Clone, Copy)]
    struct Calls {
        create: Create,
        join: Join,
    }

    /// The address of `name` (a NUL-terminated name), if a loaded object has it.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn find(name: &[u8]) -> Option<*mut c_void> {
        debug_assert_eq!(name.last(), Some(&0));
        // SAFETY: `name` ends in NUL, and `DEFAULT` is the platform's
        // `RTLD_DEFAULT`, a handle `dlsym` accepts at any time.
        let at = unsafe { dlsym(DEFAULT, name.as_ptr().cast()) };
        (!at.is_null()).then_some(at)
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn calls() -> Option<Calls> {
        static CALLS: OnceLock<Option<Calls>> = OnceLock::new();
        *CALLS.get_or_init(|| {
            let create = find(b"pthread_create\0")?;
            let join = find(b"pthread_join\0")?;
            // SAFETY: both names are the POSIX functions, whose C signatures
            // `Create` and `Join` spell: `pthread_t` is an unsigned long on
            // Linux and a pointer on macOS, either way `usize` wide.
            Some(unsafe {
                Calls {
                    create: std::mem::transmute::<*mut c_void, Create>(create),
                    join: std::mem::transmute::<*mut c_void, Join>(join),
                }
            })
        })
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    fn calls() -> Option<Calls> {
        None
    }

    /// The cores this process may run on, looked up once; 1 where the lookup
    /// fails, which checks in one piece.
    pub(super) fn count() -> usize {
        static COUNT: OnceLock<usize> = OnceLock::new();
        *COUNT.get_or_init(|| if calls().is_none() { 1 } else { cores() })
    }

    #[cfg(target_os = "linux")]
    fn cores() -> usize {
        type Affinity = unsafe extern "C" fn(c_int, usize, *mut u64) -> c_int;
        let Some(at) = find(b"sched_getaffinity\0") else {
            return 1;
        };
        // SAFETY: `sched_getaffinity(pid_t, size_t, cpu_set_t *)`, whose
        // signature `Affinity` spells.
        let affinity = unsafe { std::mem::transmute::<*mut c_void, Affinity>(at) };
        let mut set = [0u64; 16];
        // SAFETY: `set` is `size_of_val(&set)` bytes, all of them writable.
        let got = unsafe { affinity(0, std::mem::size_of_val(&set), set.as_mut_ptr()) };
        if got != 0 {
            return 1;
        }
        set.iter()
            .map(|w| w.count_ones() as usize)
            .sum::<usize>()
            .max(1)
    }

    #[cfg(not(target_os = "linux"))]
    fn cores() -> usize {
        std::thread::available_parallelism().map_or(1, |n| n.get())
    }

    /// One chunk and the first bad byte found in it, offset from the input.
    struct Job {
        from: *const u8,
        len: usize,
        start: usize,
        found: Option<usize>,
    }

    extern "C" fn work(arg: *mut c_void) -> *mut c_void {
        // SAFETY: `arg` is a `Job` of `each`'s list, which outlives the
        // thread (joined before the list is read) and no one else touches
        // until then; its bytes are a stretch of the borrowed input.
        unsafe {
            let job = &mut *arg.cast::<Job>();
            let bytes = std::slice::from_raw_parts(job.from, job.len);
            job.found = super::piece(bytes).err().map(|at| job.start + at);
        }
        std::ptr::null_mut()
    }

    /// Each chunk between two cuts checked, the first on this thread and the
    /// rest on threads of their own; the earliest bad byte of all, as a serial
    /// check would report it.
    pub(super) fn each(bytes: &[u8], cuts: &[usize]) -> Result<(), usize> {
        let mut jobs: Vec<Job> = cuts
            .windows(2)
            .map(|w| Job {
                from: bytes[w[0]..w[1]].as_ptr(),
                len: w[1] - w[0],
                start: w[0],
                found: None,
            })
            .collect();
        let base = jobs.as_mut_ptr();
        let calls = calls();
        let mut started = Vec::with_capacity(jobs.len());
        for i in 1..jobs.len() {
            // SAFETY: `i` is inside `jobs`, which is not reached by reference
            // until every thread below was joined.
            let job = unsafe { base.add(i) }.cast::<c_void>();
            let handle = calls.and_then(|c| {
                let mut thread = 0usize;
                // SAFETY: `pthread_create` with default attributes; `work`
                // reads only `job`, see there.
                let got = unsafe { (c.create)(&mut thread, std::ptr::null(), work, job) };
                (got == 0).then_some(thread)
            });
            if handle.is_none() {
                work(job);
            }
            started.push(handle);
        }
        if !jobs.is_empty() {
            work(base.cast());
        }
        for thread in started.into_iter().flatten() {
            let join = calls
                .expect("a thread was started, so the calls were found")
                .join;
            // SAFETY: `thread` was started above and is joined once.
            if unsafe { join(thread, std::ptr::null_mut()) } != 0 {
                // A thread that may still write its job must not outlive it.
                std::process::abort();
            }
        }
        jobs.iter()
            .filter_map(|j| j.found)
            .min()
            .map_or(Ok(()), Err)
    }
}

/// `n` cuts through `bytes`, none of them inside a character.
///
/// A continuation byte is `10xxxxxx`, so a cut walks forward off one - at most
/// three times, since a fourth would be malformed and the chunk that holds it
/// says so. Every chunk therefore begins where a character begins, which is
/// what makes checking them separately the same check as checking the whole:
/// no sequence is split, and no chunk can accept a truncated one that the
/// chunk before it left behind.
fn char_boundaries(bytes: &[u8], n: usize) -> Vec<usize> {
    let mut cuts = Vec::with_capacity(n + 1);
    cuts.push(0);
    for k in 1..n {
        let mut at = bytes.len() / n * k;
        for _ in 0..3 {
            if at < bytes.len() && bytes[at] & 0xC0 == 0x80 {
                at += 1;
            }
        }
        cuts.push(at);
    }
    cuts.push(bytes.len());
    cuts.dedup();
    cuts
}

/// Kani's bounded proofs of the check (`cargo kani`, #2554).
#[cfg(kani)]
mod proofs;

#[cfg(test)]
mod tests {
    #[cfg(feature = "threads")]
    use super::CHUNKED_ABOVE;
    use super::{CheckedText, piece, validate};

    #[test]
    #[cfg(feature = "map")]
    #[cfg_attr(miri, ignore = "Miri cannot map a file")]
    fn a_mapped_file_is_text_when_it_is_read_as_text() {
        let path = std::env::temp_dir().join(format!("checked-text-{}", std::process::id()));
        std::fs::write(&path, "Oslo;3\n").expect("write");
        let file = std::fs::File::open(&path).expect("open");
        let pages = super::OnDemand::new(super::map(&file).expect("map"));
        assert_eq!(pages.text(), Ok("Oslo;3\n"));
        std::fs::write(&path, b"ok\xFF").expect("write");
        let file = std::fs::File::open(&path).expect("open");
        let pages = super::OnDemand::new(super::map(&file).expect("map"));
        assert_eq!(pages.bytes(), b"ok\xFF");
        assert_eq!(pages.text(), Err(2));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn bytes_on_demand_are_checked_once_and_only_when_asked() {
        let pages = super::OnDemand::new(b"Oslo;3".to_vec());
        assert_eq!(pages.bytes(), b"Oslo;3");
        assert!(!pages.is_checked(), "reading the bytes checks nothing");
        let first = pages.text().expect("text");
        assert!(pages.is_checked());
        let again = pages.text().expect("text");
        assert!(std::ptr::eq(first, again), "the same view, not a new one");
        let broken = super::OnDemand::new(b"ok\xFFno".to_vec());
        assert_eq!(broken.text(), Err(2));
        assert_eq!(broken.text(), Err(2));
    }

    #[test]
    fn checked_text_is_text_and_a_break_is_refused_where_it_is() {
        let text = CheckedText::check(b"Hamburg;12.0".to_vec()).expect("text");
        assert_eq!(&*text, "Hamburg;12.0");
        assert_eq!(text.into_string(), "Hamburg;12.0");
        assert_eq!(CheckedText::check(b"ok\xFFno".to_vec()).err(), Some(2));
        let view: CheckedText<&[u8]> = CheckedText::check("aä€𝄞b".as_bytes()).expect("text");
        assert_eq!(view.chars().count(), 5);
    }

    fn serial(bytes: &[u8]) -> Result<(), usize> {
        std::str::from_utf8(bytes)
            .map(|_| ())
            .map_err(|e| e.valid_up_to())
    }

    /// Big enough to be chunked, and multi-byte throughout so that cuts land
    /// inside characters rather than only between them.
    #[cfg(feature = "threads")]
    fn big() -> Vec<u8> {
        let unit = "aä€𝄞b";
        unit.repeat(CHUNKED_ABOVE / unit.len() + 4096).into_bytes()
    }

    #[test]
    #[cfg(feature = "threads")]
    #[cfg_attr(miri, ignore = "megabytes of input; Miri runs the small ones")]
    fn a_chunked_check_accepts_what_a_serial_one_accepts() {
        let bytes = big();
        assert!(bytes.len() > CHUNKED_ABOVE, "the test input is not chunked");
        assert_eq!(validate(&bytes), Ok(()));
        assert_eq!(validate(&bytes), serial(&bytes));
    }

    #[test]
    #[cfg(feature = "threads")]
    #[cfg_attr(miri, ignore = "megabytes of input; Miri runs the small ones")]
    fn a_break_anywhere_is_found_where_a_serial_check_finds_it() {
        // Around each cut and at a stride that is coprime with the character
        // width, so the corruption lands on lead bytes and continuation bytes
        // alike - a truncated sequence at a chunk's end is the case chunking
        // could get wrong, and this is where it would show.
        let base = big();
        let cuts = super::char_boundaries(&base, super::threads());

        let mut probes: Vec<usize> = (0..base.len()).step_by(7919).collect();
        for cut in &cuts {
            probes.extend((cut.saturating_sub(8)..(cut + 8).min(base.len())).step_by(1));
        }

        for at in probes {
            let mut bytes = base.clone();
            bytes[at] = 0xFF; // in no position a valid UTF-8 byte
            assert_eq!(
                validate(&bytes),
                serial(&bytes),
                "byte {at} of {}",
                bytes.len()
            );
        }
    }

    #[test]
    #[cfg(feature = "threads")]
    #[cfg_attr(miri, ignore = "megabytes of input; Miri runs the small ones")]
    fn the_earliest_break_is_the_one_reported() {
        // One break per chunk: whichever core finishes first, the offset is
        // the first one, so a rejected file names the same byte on every
        // machine.
        let mut bytes = big();
        let cuts = super::char_boundaries(&bytes, super::threads());
        assert!(cuts.len() > 2, "one chunk proves nothing here");
        for w in cuts.windows(2) {
            bytes[w[0] + (w[1] - w[0]) / 2] = 0xFF;
        }
        assert_eq!(validate(&bytes), serial(&bytes));
    }

    /// The check of one piece gives the standard library's answer - verdict
    /// and offset - for every one- and two-byte sequence, and for every
    /// two-byte sequence followed by a third and fourth byte drawn from the
    /// bytes UTF-8 treats differently. Each sits once at the start, once in
    /// the middle of a long ASCII text and once across the 64-byte blocks a
    /// SIMD check reads, so that with `simd` the vector path is the one
    /// answering and its block edges are crossed.
    #[test]
    fn one_piece_answers_as_the_standard_library_does() {
        let edges: [u8; 12] = [
            0x00, 0x41, 0x7F, 0x80, 0xBF, 0xC0, 0xC2, 0xDF, 0xE0, 0xED, 0xF0, 0xF4,
        ];
        // Each case is its bytes and their count, so that building the set
        // allocates once: under Miri, a heap block per case cost minutes.
        let mut cases: Vec<([u8; 4], usize)> = Vec::new();
        for a in 0..=255u8 {
            cases.push(([a, 0, 0, 0], 1));
            for b in 0..=255u8 {
                cases.push(([a, b, 0, 0], 2));
            }
        }
        for &a in &[0xE0u8, 0xE1, 0xED, 0xEF, 0xF0, 0xF1, 0xF4, 0xF5] {
            for b in 0x7Fu8..=0xC1 {
                for &c in &edges {
                    cases.push(([a, b, c, 0], 3));
                    for &d in &edges {
                        cases.push(([a, b, c, d], 4));
                    }
                }
            }
        }
        let ascii = |n: usize| vec![b'a'; n];
        // Miri runs every case some thousand times slower: about 150 000 of
        // them, four times each, held the CI job past its 90 minutes. Under
        // Miri a spread of them is checked - what it adds is the memory model,
        // and the whole set runs on every `cargo test`.
        let stride = if cfg!(miri) { 211 } else { 1 };
        for (case, len) in cases.iter().step_by(stride) {
            for (head, tail) in [(0, 0), (100, 0), (61, 70), (127, 3)] {
                let mut bytes = ascii(head);
                bytes.extend_from_slice(&case[..*len]);
                bytes.extend(ascii(tail));
                assert_eq!(piece(&bytes), serial(&bytes), "{bytes:02X?}");
            }
        }
    }

    #[test]
    fn a_checked_run_hands_out_text_cut_from_it_and_nothing_past_it() {
        // Two lines, then a character the end of the buffer cuts in two.
        let mut bytes = "ab\n\u{e7}d\n".as_bytes().to_vec();
        bytes.extend_from_slice(&"\u{20ac}".as_bytes()[..2]);
        let mut run = super::CheckedRun::new(bytes);
        assert_eq!(run.checked(), None);
        assert_eq!(run.text(0..2), None, "nothing is text before a check");
        assert_eq!(run.check(0..99), 7, "the run stops at the cut character");
        assert_eq!(run.checked(), Some(0..7));
        assert_eq!(run.text(0..2), Some("ab"));
        assert_eq!(run.text(3..6), Some("\u{e7}d"));
        assert_eq!(run.text(4..6), None, "not where a character begins");
        assert_eq!(run.text(3..9), None, "past the run");
        assert_eq!(run.check(99..120), 9, "a range past the end is the end");
        assert_eq!(run.text(0..2), None, "the run is the one checked last");
        assert_eq!(run.text(9..9), Some(""));
        assert_eq!(run.check(0..4), 3, "the range's end cuts a character");
        assert_eq!(run.check(0..5), 5);
        assert_eq!(run.text(0..2), Some("ab"));
        assert_eq!(run.text(3..6), None, "past the range checked");
        run.get_mut().push(0xAC);
        assert_eq!(run.checked(), None, "changed bytes are forgotten");
        assert_eq!(run.text(0..0), None);
        assert_eq!(run.check(3..10), 10);
        assert_eq!(run.text(7..10), Some("\u{20ac}"));
        assert_eq!(run.into_inner().len(), 10);
    }

    #[test]
    fn a_checked_run_stops_at_a_byte_that_is_not_text_and_goes_on_past_it() {
        let mut run = super::CheckedRun::new(&b"ok\nn\xFFo\nyes\n"[..]);
        assert_eq!(run.check(0..usize::MAX), 4);
        assert_eq!(run.text(0..2), Some("ok"));
        assert_eq!(run.text(3..6), None, "the line holds the bad byte");
        assert_eq!(run.check(7..11), 11);
        assert_eq!(run.text(7..10), Some("yes"));
        assert_eq!(run.bytes().len(), 11);
        assert_eq!(*run.get_ref(), &b"ok\nn\xFFo\nyes\n"[..]);
    }

    #[test]
    fn a_checked_run_over_bytes_that_move_has_nothing_checked() {
        // An owner whose `as_ref` hands out other bytes than it was checked
        // with: what was checked says nothing about them.
        struct Turning(std::cell::Cell<bool>, Vec<u8>, Vec<u8>);
        impl AsRef<[u8]> for Turning {
            fn as_ref(&self) -> &[u8] {
                if self.0.replace(false) {
                    &self.1
                } else {
                    &self.2
                }
            }
        }
        let turning = Turning(std::cell::Cell::new(true), b"text".to_vec(), vec![0xFF; 4]);
        let mut run = super::CheckedRun::new(turning);
        assert_eq!(run.check(0..usize::MAX), 4);
        assert_eq!(run.text(0..4), None);
    }

    #[test]
    fn a_small_input_is_checked_in_one_piece() {
        assert_eq!(validate("Hamburg;12.0\n".as_bytes()), Ok(()));
        assert_eq!(validate(b""), Ok(()));
        assert_eq!(validate(b"ok\xFFno"), Err(2));
    }
}

/// The README's example, run as a test.
#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
