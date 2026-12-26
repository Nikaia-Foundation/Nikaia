# checked-text

Bytes checked as UTF-8 once and handed out as text from then on, without
checking them again. That is the point: a 13 GB mapping is checked once,
not once per view. A buffer that is text only in part (a stream's chunk,
which may end inside a character) is a `CheckedRun`: a stretch of it is
checked once, and the text of any range inside it is cut out without a
check. Optional features:

* `threads`: a large input (1 MiB and more) is checked in chunks on threads
  of its own, cut only where a character begins, and reports the same first
  bad byte a serial check would. The thread functions (`pthread_create`,
  `pthread_join`, `sched_getaffinity`) are looked up with `dlsym` when such an
  input first comes, so a program that checks only small texts never binds
  them at start (ADR-platform-layer-v1: one platform call each). A lookup or
  a thread start that fails leaves its chunk to the calling thread.
* `map`: a file mapped as bytes, to be checked as text when it is read as
  text (`OnDemand`).
* `simd`: each piece is checked with `simdutf8`, which gives the standard
  library's verdict and the same offset for a bad byte; a test holds it to
  `std::str::from_utf8` across the vector check's block edges.

No dependencies without features.

```rust
use checked_text::CheckedText;

let text = CheckedText::check(b"Oslo;3".to_vec()).expect("text");
assert_eq!(&*text, "Oslo;3");
assert_eq!(CheckedText::check(b"ok\xFFno".to_vec()).err(), Some(2));
```

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `as_str` (so `Deref`) | `str::from_utf8_unchecked` | `check` validated the bytes before the value existed, and they are reached only through `&self`: nothing hands out a way to change them |
| `into_string` | `String::from_utf8_unchecked` | validated in `check`, owned here since |
| `into_str` | `str::from_utf8_unchecked` | validated in `check`, borrowed shared for `'a` since |
| `CheckedRun::text` | `str::from_utf8_unchecked` | `check` validated `bytes[from..to]` and recorded the bytes' address and length; `text` hands out only a range inside that stretch, only while `as_ref` still gives that address and length, and only where both its ends begin a character (inside text, every byte that does not continue a character begins one). The bytes are reached mutably only through `get_mut`, which forgets the stretch first, and a `&[u8]` rules out interior mutability, so unchanged address and length mean unchanged bytes |
| `OnDemand::text` | `str::from_utf8_unchecked` | the `OnceLock` holds `Ok` only after the whole of the bytes was validated, and they are reached only through `&self` |
| `lazy_threads::find` (feature `threads`) | `dlsym` | the name ends in NUL and the handle is the platform's `RTLD_DEFAULT` |
| `lazy_threads::calls`, `cores` | `transmute` of a looked-up address to a function | each name is the POSIX or Linux function whose C signature the type spells; `pthread_t` is `usize` wide on Linux and macOS |
| `lazy_threads::each` | `pthread_create`, `pthread_join` | each thread gets a pointer to its own `Job`, a disjoint element of a list that is not reached by reference until every thread was joined; a join that fails aborts rather than let a thread outlive its job |
| `lazy_threads::work` | `&mut *arg`, `slice::from_raw_parts` | the `Job` is the one `each` handed this thread alone, and its bytes are a stretch of the input `each` borrows for the whole check |
| `map` (feature `map`) | `memmap2::Mmap::map` | a private, read-only mapping. **One caveat is accepted, not ruled out**: another process that truncates or rewrites the file while it is mapped changes what this value reads. That is true of every memory map, and it is why a program that maps a file must own it for the duration. |

The chunked check's correctness is part of the argument. A cut walks forward
off at most three continuation bytes, so every chunk begins where a character
begins, and checking the chunks separately is the same check as checking the
whole. Tests compare it with a serial check at every cut.

## Kani's proofs

`src/proofs.rs`, under `cargo kani` (`cfg(kani)`, no features: the serial
check):

| harness | what it checks | bound |
| :--- | :--- | :--- |
| `check_accepts_what_from_utf8_accepts` | `CheckedText::check` of a `&[u8]` is `Ok` exactly when `std::str::from_utf8` is, else `Err` at its `valid_up_to`; `as_str` and `into_str` are the input's own bytes | every byte string up to 8 bytes |
| `an_owned_text_reads_back_as_its_bytes` | the same for a `Vec<u8>`; the text and `into_string` are the input's own buffer, unmoved | every byte string up to 8 bytes |
| `on_demand_accepts_what_from_utf8_accepts` | `OnDemand::text` answers as `from_utf8`, checks once, and answers the same again | every byte string up to 8 bytes |
| `a_checked_run_hands_out_only_text` | after `CheckedRun::check` of any range, the stretch is text and handed out whole; `text` of any range is `Some` only inside it and where `from_utf8` accepts, as the input's own bytes; `get_mut` forgets it | every byte string up to 4 bytes, every pair of ends up to 5 (8 bytes ran CBMC out of memory) |

Eight bytes hold two four-byte sequences, so every kind of sequence, cut and
bad byte appears in them. The chunked check has no harness: its cuts against
the serial check ran CBMC out of memory (15 GB) at 4 bytes and two chunks, so
the tests above stay its check.

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test && cargo test --all-features
cargo clippy --all-features --all-targets -- -D warnings
cargo +nightly miri test --all-features                       # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test --all-features
```

`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.

Miri runs the small tests. The megabyte inputs and the mapping are skipped
there: Miri cannot map a file and would take hours on megabytes.
