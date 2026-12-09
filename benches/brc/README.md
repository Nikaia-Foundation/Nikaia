# The One Billion Row Challenge: Nikaia against Rust

[`examples/1brc.nika`](../../examples/1brc.nika) describes the whole input file
as a grammar and aggregates it with a fold. This bench measures it, the
program a Nikaia programmer writes first, and one written for speed, against
the same aggregation written in Rust:

| program | what it is |
|---|---|
| [`naive.rs`](src/bin/naive.rs) | what a competent Rust programmer writes first: `read_to_string`, `str::lines`, `split_once`, a `HashMap` with the default hasher |
| [`naive.nika`](naive.nika) | the same in Nikaia: `fs::read_to_string`, `lines`, `find` and `split_at` at the `;`, the temperature read digit by digit as `naive.rs` reads it, over its bytes, `std`'s `HashMap` (its own type over `hashbrown`'s table, with Fx hashing and text keys compared by words) |
| [`ai1.rs`](src/bin/ai1.rs), AI variant 1 | written by an AI assistant at medium effort, in one request, as an optimised solution; what a 1BRC entry looks like before it is parallelised: `mmap` (`unsafe`), raw bytes with **no UTF-8 validation**, one `memchr` searcher over the whole file, the separator found by walking back from the line's end, integer temperatures, a word-at-a-time hash |
| [`ai2.rs`](src/bin/ai2.rs), AI variant 2 | written by the same AI assistant over several rounds, each measured with callgrind and improved: a SIMD compare finds the `;` (SSE2; AVX2 where the CPU level has it), a word hash of the name (crc32c where the CPU level has it), a branch-free temperature parse, an own open-addressing table, the end of the input run from a padded copy so that nothing reads past the end; `mmap` and `unsafe` throughout, **no UTF-8 validation** |
| [`examples/1brc.nika`](../../examples/1brc.nika) | a grammar over the whole file read as `Bytes`, a `par_fold`, names that are slices of a mapped file, `std`'s `HashMap` keyed by them, each name checked as UTF-8 once, where it is printed |
| [`fast.nika`](fast.nika) | the building blocks of AI variant 2 as far as today's `std` has them: the mapped file read as `Bytes`, each row's `;` looked for in the 32 bytes from its start with `simd::Fixed[u8, 32]` (`simd::load`, `eq`, `first()`), each load proved inside the input (the line's end follows from the temperature's shape), the name's first sixteen bytes read as two words with `u64_le`, cut to the name by a mask looked up by its length and no branch, as its hash and key, the temperature from one word without a branch, an own open-addressing table in a `Vec`, the last rows read from a copy with zeros behind them; no `unsafe`, each station's name checked as UTF-8 once, where it is printed. On more than one core it cuts the file with `par_pieces` and folds the pieces with `Par::fold` |
| [`fast-unsafe.nika`](fast-unsafe.nika) | `fast.nika` with the claims a programmer who knows the 1BRC format vouches for, each in `unsafe { assume(…) }` (ADR-376): the table's index in range, a name of at most 100 bytes inside the input, the `;` at least 16 bytes before the end, the temperature's `.` as its second, third or fourth byte, its value at most 99.9, fewer than 10 000 stations, the sums and counts below 10^15 and 10^12. Every one holds for a valid 1BRC file. Where the CPU level has `crc32` (`x86-64-v3`), it hashes the name's two words with `hash::crc32c`, chosen while it is built |
| human-written Rust and C++ ([`brc.nika`](brc.nika), [`human/`](human)) | [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), fetched at a fixed commit (it has no licence, so nothing of it is in the repository); [sheplu `1brc`](https://github.com/sheplu/1brc)'s `v12_pairs`, fetched at a fixed commit (MIT, written for aarch64 macOS: [`human/sheplu/x86-64.patch`](human/sheplu/x86-64.patch) compiles its NEON functions on aarch64 only and its Darwin QoS call nowhere else, and changes nothing else; its later stages, `v19` on, are NEON and do not build on x86-64); and automataIA's [`v20_safe`](https://github.com/automataIA/1brc-rs) and `v16_flat_table` (MIT, in [`human/automataia`](human/automataia), `v16` derived and corrected by its patch); and in C++ [lehuyduc `1brc-simd`](https://github.com/lehuyduc/1brc-simd), fetched at a fixed commit (no licence either); all five run on every core |

Each pair is compared like for like: `naive.nika` with `naive.rs`, `1brc.nika`
with the two AI variants, `fast.nika` with AI variant 2, `fast-unsafe.nika` with the human-written
programs. They are the comparison that counts for speed.

## How it is measured

```sh
nikaia run benches/brc/brc.nika             # the table below, 1 000 000 rows
nikaia run benches/brc/brc.nika -- 200000   # quicker
nikaia run benches/brc/brc.nika -- 200000 --tsv   # the rows of the daily history
```

* **Counts, not a clock.** Instructions and mispredicted branches per row,
  counted by callgrind (`--branch-sim=yes`) over the whole process. On a shared
  machine the same binaries swap places from one timed round to the next; a
  count does not move.
* **The same answer first.** Every program's output is compared byte for byte
  with `naive`'s, at each setting, including Nikaia's on every core,
  before anything is counted.
* **Release builds on both sides.** The Rust programs are `cargo build
  --release` (`opt-level = 3`, no overflow checks). Nikaia's is a project built
  with `nikaia build` at `opt-level = 3`, no debug assertions; it keeps the
  overflow checks the language promises. **Neither side uses link-time
  optimisation.**
* **Two modes for `1brc.nika` and `fast.nika`.** `fast-unsafe.nika` is
  counted optimized only: what it is for is its assumes believed.
  * **Nikaia safe**: no optimization on; what is proved is the same in
    every build (ADR-361 D14). Every index and overflow check is kept, proved ones included, and
    the emitted Rust holds no `unsafe` at all (ADR-378), so every guarantee
    of safe Rust holds for it, as for any safe Rust program over its `std`.
  * **Nikaia optimized**: every `optimization` on (`remove-bounds-checks`,
    `remove-overflow-checks`, `skip-free-at-exit`). A
    check the compiler proved is written without it, in `unsafe` Rust
    (`nikaia_std::proven`, ADR-prover-walk-v1 D6); an `assume` is believed, as
    `core::hint::assert_unchecked`; the memory `main` holds at its end is
    left to the operating system, through an allocator that is `unsafe` too.
    A check that is not proved stays. The program means the same; what
    stands behind a removed check is the prover, or for an `assume` the
    programmer, no longer the Rust compiler.
* **Two codegen-unit settings, the same on both sides each time: 1 and 16**
  (release's default). Which unit rustc puts a function in decides whether
  LLVM inlines it into the hot loop: `hashbrown`'s `entry` on both sides, and on
  Nikaia's also the grammar runtime's `advance`. AI variant 1 inlines the
  entry at 1 unit and not at 16, 42 instructions a row apart. `1brc.nika`
  inlines the entry at both since #695 (what a fold's step calls is
  `#[inline(always)]`), and with `hashbrown`'s probe in it since `std`'s map
  is its own type (ADR-grammar-lowering-v1 D5: `entry` always inlined, a text key compared
  and hashed by words, a search per length class), and the
  runtime's `advance` at both since it is `#[inline(always)]` too (9.0 a row
  at 1 unit). One setting alone would pick the winner,
  so the table shows both. `brc.nika` sets the count per run:
  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS` for the Rust programs, each setting in
  a target directory of its own, and `CARGO_PROFILE_DEV_CODEGEN_UNITS` for the
  Nikaia project (a project cannot say it yet, #692). Each Rust program is a
  binary of its own, for the same reason.
* **Nikaia without overflow checks** is the same project built with
  `RUSTFLAGS="-C overflow-checks=off"`, to say what the checks cost.
* **One core.** AI variant 2 runs on one, so `fast.nika` is counted at
  `user-pool = 1` in its runtime configuration (ADR-threads-v1 D2), where
  `task::cores()` is 1 and it scans the file in one loop. Its run at the
  default pool, which folds `par_pieces`, is checked for its output and not
  counted: under callgrind the number of pieces, each a table to fill and
  merge, depends on how the threads were scheduled.
* **The CPU level** is `x86-64` (SSE2), the default on both sides. The rows
  marked `x86-64-v3` (AVX2, BMI2, SSE 4.2) build AI variant 2 with
  `RUSTFLAGS="-C target-cpu=x86-64-v3"` and `fast.nika` with `nikaia build
  --cpu=x86-64-v3`, at the same unit counts.
* **The human-written programs** are built by `human/build.sh` at the bench's
  settings (`opt-level = 3`, no LTO, `panic = "unwind"`, 1 and 16 units,
  `x86-64` and `x86-64-v3`), overriding their projects' profiles, and once as
  their authors build them. lehuyduc's C++ is built with its authors' `g++ -O3
  -std=c++17` at `x86-64-v3` (it is AVX2 throughout and does not compile for
  `x86-64`), its thread count compiled in, at the core count and at one; a
  single translation unit has no codegen units, so its one count stands in
  both columns, and its counts include the process it forks. They run on every core; callgrind runs the threads
  one at a time and counts them all, so a count is the total work. beowolx and
  sheplu are also counted at one thread (`FAST1BRC_THREADS=1`,
  `OBRC_THREADS=1`); sheplu's thread count is otherwise set to the core
  count, its own default being 8. The authors' own build
  is `target-cpu=native`, which callgrind cannot run where `native` has
  AVX-512; their profile at `x86-64-v3` is counted instead.
* **Length in tokens**, by [`scripts/tokens.nika`](../../scripts/tokens.nika), the
  same rule for both languages: identifiers, keywords, numbers, literals and
  operators count, comments and whitespace do not, `use` lines do. Each file is
  counted whole.
* **The input** is `gen`'s: 413 stations, the count the real file has, about a
  quarter of the names non-ASCII, from a fixed seed.

## The table

Nikaia 0.0.1194, rustc 1.97.0, Intel Xeon @ 2.10 GHz, 4 cores; callgrind,
1 000 000 rows, per row:

| | instructions, 1 unit | mispredictions, 1 unit | instructions, 16 units | mispredictions, 16 units | tokens |
|---|---|---|---|---|---|
| Rust, `naive`: the file read into a `String`, line by line, `split_once` at the `;`, `std`'s `HashMap` with its default hasher | 841.0 | 9.24 | 859.0 | 8.61 | 556 |
| Nikaia, `naive.nika`: the same as `naive` in Nikaia, `fs::read_to_string`, `lines`, `find` at the `;`, `std`'s `HashMap` (Fx hash) | 359.0⁴ | 6.41 | 350.3⁴ | 6.71 | 375³ |
| Rust, AI variant 1 (`ai1`): the file mapped, no UTF-8 check, one `memchr` search for the line ends, integer temperatures, a word hash | 270.9 | 3.70 | 312.4 | 3.61 | 879 |
| Rust, AI variant 2 (`ai2`): the file mapped, no UTF-8 check, a SIMD search for the `;`, a branch-free temperature, its own table | 147.4 | 0.38 | 147.4 | 0.38 | 1775 |
| **Nikaia safe**, `examples/1brc.nika`: the mapped file as `Bytes`, described as a grammar and folded with `par_fold`, `std`'s `HashMap` keyed by the names as byte runs, each station's name checked as UTF-8 once, where it is printed; every check kept, no `unsafe` in the emitted Rust | 160.7¹⁴ | 1.08 | 166.9¹⁴ | 1.11 | 654¹⁴ |
| **Nikaia optimized**, `examples/1brc.nika`: the same grammar and fold; proved checks removed in `unsafe` Rust | 157.7¹⁴ | 1.01 | 163.8¹⁴ | 1.03 |  |
| Nikaia optimized, `examples/1brc.nika`, overflow checks off: the same, to show what the overflow checks cost | 163.9¹² | 1.13 | 176.7¹² | 1.13 |  |
| **Nikaia safe**, `fast.nika`: the mapped file as `Bytes`, a SIMD search for the `;`, the name as two words keying its own table, a branch-free temperature, each station's name checked as UTF-8 once; every check kept, no `unsafe` in the emitted Rust | 141.4³ | 0.14 | 145.0³ | 0.14 | 1603³ |
| **Nikaia optimized**, `fast.nika`: the same program; proved checks removed in `unsafe` Rust | 94.3¹ | 0.14 | 94.3¹ | 0.14 |  |
| Nikaia optimized, `fast.nika`, overflow checks off: the same, to show what the overflow checks cost | 91.3³ | 0.14 | 91.3³ | 0.14 |  |
| **Nikaia optimized**, `fast-unsafe.nika`: `fast.nika` plus the 1BRC format's guarantees as `assume`s (lengths, ranges, station count), crc32c where the CPU has it; assumes believed, proved checks removed in `unsafe` Rust | 86.4¹ | 0.14 | 86.4¹ | 0.14 | 1981 |
| Rust, AI variant 2 (`ai2`), `x86-64-v3`: the same program, AVX2 and crc32c | 132.7 | 0.27 | 132.7 | 0.27 |  |
| Nikaia safe, `fast.nika`, `x86-64-v3`: the same program built for AVX2 | 136.4³ | 0.13 | 138.0³ | 0.14 |  |
| Nikaia optimized, `fast.nika`, `x86-64-v3`: the same program built for AVX2 | 88.2³ | 0.14 | 88.3³ | 0.14 |  |
| Nikaia optimized, `fast-unsafe.nika`, `x86-64-v3`: the same program built for AVX2, hashing with crc32c | 78.4³ | 0.14 | 78.4³ | 0.14 |  |
| Rust, human: [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), 4 threads: a piece of the mapped file per thread (`unsafe`), the `;` found a word at a time, the name's words as key into its own table, each station's name checked as UTF-8 once | 133.7 | 0.47 | 131.3 | 0.47 | 12907 |
| Rust, human: [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), 1 thread | 133.1 | 0.47 | 130.8 | 0.48 | |
| Rust, human: [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), `x86-64-v3`, 4 threads | 93.4 | 0.69 | 91.5 | 0.30 | |
| Rust, human: [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), as its authors build it (`native`, fat LTO, 1 unit, `panic = "abort"`) | not countable with callgrind (AVX-512) | | | | |
| Rust, human: [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), its authors' profile at `x86-64-v3` | 92.2 | 0.69 | | | |
| Rust, human: [sheplu `v12_pairs`](https://github.com/sheplu/1brc), on x86-64, 4 threads: `pread` into a buffer per thread, two rows parsed interleaved, the `;` looked for in a fixed 16-byte window, its own table that grows | 149.2 | 0.76 | 152.2 | 0.57 | at most 17654 |
| Rust, human: [sheplu `v12_pairs`](https://github.com/sheplu/1brc), on x86-64, 1 thread | 147.6 | 0.73 | 150.6 | 0.54 | |
| Rust, human: [sheplu `v12_pairs`](https://github.com/sheplu/1brc), on x86-64, `x86-64-v3`, 4 threads | 132.0 | 0.57 | 131.3 | 0.69 | |
| Rust, human: [sheplu `v12_pairs`](https://github.com/sheplu/1brc), on x86-64, as its authors build it (`native`, fat LTO, 1 unit, `panic = "abort"`) | not countable with callgrind (AVX-512) | | | | |
| Rust, human: [sheplu `v12_pairs`](https://github.com/sheplu/1brc), on x86-64, its authors' profile at `x86-64-v3` | 131.7 | 0.57 | | | |
| Rust, human: [automataIA `v20_safe`](https://github.com/automataIA/1brc-rs), 4 threads: no `unsafe` (`forbid`), the file copied in through `std::io`, a piece per thread, `memchr`, `hashbrown` with `rapidhash` | 210.4 | 1.60 | 216.1 | 1.60 | 5961 |
| Rust, human: [automataIA `v20_safe`](https://github.com/automataIA/1brc-rs), `x86-64-v3`, 4 threads | 185.2 | 1.60 | 190.9 | 1.60 | |
| Rust, human: [automataIA `v20_safe`](https://github.com/automataIA/1brc-rs), as its authors build it (`native`, fat LTO, 1 unit, `panic = "abort"`) | not countable with callgrind (AVX-512) | | | | |
| Rust, human: [automataIA `v20_safe`](https://github.com/automataIA/1brc-rs), its authors' profile at `x86-64-v3` | 187.7 | 1.60 | | | |
| Rust, human: [automataIA `v16_flat_table`](https://github.com/automataIA/1brc-rs), derived and corrected, 4 threads: a piece of the mapped file per thread, its own flat table with the names inline as 32 bytes compared in one SIMD step | 208.0 | 0.57 | 208.0 | 0.57 | 3963 |
| Rust, human: [automataIA `v16_flat_table`](https://github.com/automataIA/1brc-rs), derived and corrected, `x86-64-v3`, 4 threads | 197.7 | 0.57 | 197.7 | 0.57 | |
| Rust, human: [automataIA `v16_flat_table`](https://github.com/automataIA/1brc-rs), derived and corrected, as its authors build it (`native`, fat LTO, 1 unit, `panic = "abort"`) | not countable with callgrind (AVX-512) | | | | |
| Rust, human: [automataIA `v16_flat_table`](https://github.com/automataIA/1brc-rs), derived and corrected, its authors' profile at `x86-64-v3` | 198.6 | 0.57 | | | |
| C++, human: [lehuyduc `1brc-simd`](https://github.com/lehuyduc/1brc-simd), `g++ -O3`, `x86-64-v3`, 4 threads: AVX2 throughout, a piece of the mapped file per thread, its own hash table comparing names as 32-byte vectors | 86.6 | 0.48 | 86.6 | 0.48 | 5412 |
| C++, human: [lehuyduc `1brc-simd`](https://github.com/lehuyduc/1brc-simd), `g++ -O3`, `x86-64-v3`, 1 thread | 81.4 | 0.46 | 81.4 | 0.46 | |
| C++, human: [lehuyduc `1brc-simd`](https://github.com/lehuyduc/1brc-simd), `g++ -O3`, as its authors build it (`native`) | not countable with callgrind (AVX-512) | | | | |

¹ Counted again at Nikaia 0.0.1634 with the same method (`user-pool = 1`, as `brc.sh` runs a one-core program), after a list of zeros was taken from the allocator zeroed (#3317). The other rows are 0.0.1194's.

² Counted again at Nikaia 0.0.1637 by `brc.sh`, after the grammar runtime searches the first 16 bytes of a field for `;` and the line end inline (winnow-grammar #60, #3200); the file is one token shorter than at 0.0.1194.

³ Counted again at Nikaia 0.0.1637 by `brc.sh`. `fast.nika` merges the stations' tables through `par::pieces` now, so `merge` is a second caller of `slot_of` and the emitter marks it `#[inline(always)]` (#3208); inlined that early, the safe row loop spills more than when LLVM inlined it on its own, about 1.5 instructions a row more. Without the mark it is 156.7; `#[inline]`, a wrapper or `#[cold]` on the claim path do not get below 145. `naive.nika` compares bytes now (byte literals) and is three tokens longer.

⁴ Counted at Nikaia 0.0.1642 the way `brc.sh` builds and runs it, after a one-byte `find` reads the first 16 bytes of the text as two words and calls `memchr` only past them (#3358): 408.6 and 395.5 a row before, with 7.05 and 7.15 mispredictions. The other programs do not move (`1brc.nika` 199.9, `fast.nika` 94.3, `fast-unsafe.nika` 86.4 at 16 units, optimized).

⁵ Counted at Nikaia 0.0.1644 the way `brc.sh` builds and runs it, after the map's hash of a text key under the fast hasher moved into Nikaia (`runtime/hash.nika`, `fx_text`) with a tail of its own for a key of up to 16 bytes and for a longer one (#3347): 2.1 instructions a row fewer optimized at 16 units and at 1 unit, 3.1 fewer safe at 1 unit (against the rows of footnote ²), and the safe row at 16 units the same (202.8, 202.9 counted just before). The second Fx round with the byte `0xff` stays: a program's `String` key is a block's text, hashed by `FxHasher`, and a `str` looked up among such keys has to get the same value. Without that round the row was 185.2 optimized and 188.2 safe at 16 units. Since #3541 the round is gone: a key whose bytes the map reads (a block's text, a held view, a `str`, a byte run) is hashed by its bytes alone, a stored one and a query the same way, which took `examples/1brc.nika` from 154.9 to 150.0 instructions a row optimized and from 157.9 to 152.9 safe at 1 unit, and by 6.0 at 16 units (counted with `user-pool = 1`, Nikaia 0.0.1691). The same reads mixed the way foldhash does (the length into the multiply, a second multiply to finish) counted 153.3 optimized and 156.3 safe at 1 unit, and mixed the way rapidhash does (a full product, then a second) 157.6 and 160.6: both more instructions, the mispredictions within 0.05 M of each other, so a text key keeps `hash_bytes` (ADR-316 D5). A hash that reads one wide word past the key's end is not a candidate: ADR-320 D13 refuses the read.

⁶ Counted at Nikaia 0.0.1647 by `brc.sh`, after a cut's stash work in the grammar runtime stopped handing the out-of-line calls (the stash's growing push, the merge at the cut's end) a pointer into the input, which had made every item of the `par_fold` reload the parse position from memory (winnow-grammar `claude/fold-position-local`, #3349): against footnote ⁵, 8.0 instructions a row fewer optimized and 11.0 fewer safe at 16 units, 11.8 and 11.9 at 1 unit, the same output. Without the cut in `MEASUREMENT` the row was 180.9 optimized at 16 units, one thread.

⁷ Counted at Nikaia 0.0.1647 the way `brc.sh` builds and runs it, after a run of fixed-width grammar elements reads its first bytes as an array where that many are left (winnow-grammar `claude/fixed-run-head`, its ADR 24 §8e; #3343): the temperature after the `;`, up to the line's end, tested the remaining length seven times a row and tests it once. Against the rows of footnote ⁵, counted again just before (196.8 and 202.9 safe, 191.7 and 197.8 optimized): 6.9 instructions a row fewer optimized at both settings, 3.3 fewer safe at 1 unit and 9.3 at 16, the output byte for byte the same; the optimized row's mispredictions at 1 unit fell from 1.91 to 1.13 with the layout.

⁸ Counted at Nikaia 0.0.1648 the way `brc.sh` builds and runs it, after the end of a cut scope (`=>`, `MEASUREMENT`'s after the `;`) tests only the length of the stash of set-aside records inline and leaves everything past the scope's own single entry to a cold function (winnow-grammar `claude/cut-end-inline-test`, `rt::cut_end`; #3344): the fast pass sets nothing aside, yet the pop loop written inline computed an element's address before its test, every row. Against the rows of footnote ⁷: 5.3 instructions a row fewer optimized at both settings, 8.1 fewer safe at 1 unit and 4.1 at 16, the output byte for byte the same; the optimized rows' mispredictions rose from 1.13 to 1.68 with the layout.

⁹ Counted at Nikaia 0.0.1651 the way `brc.sh` builds and runs it, with the changes of footnotes ⁶, ⁷ and ⁸ together (winnow-grammar `claude/cut-end-combined`): the end of a cut scope tests the stash's length first, pops the leading `None`s inline and merges a recorded entry back cold on the stash moved out of the context. Measured once, against none of the rows above alone; the output the same.

¹⁰ Counted on 2026-12-06 after commit ef9668e41, built and run the way `brc.sh` does it, after the map stopped dispatching on a text key's length class twice per lookup: `runtime/hash.nika`'s `text_words` reads the key's words once, and the hash (`text_hash`) and the compare (`same_text`) both use them (#3346). Against the rows of footnote ⁶, counted again at ef9668e41 just before (the same figures): 4.7 instructions a row fewer optimized, 2.7 fewer safe and 3.8 fewer with overflow checks off at 16 units; 6.7, 8.8 and 8.8 fewer at 1 unit; the same output.

¹¹ Counted at Nikaia 0.0.1655 the way `brc.sh` builds and runs it, with the grammar runtime of footnote ⁹ and the map of footnote ¹⁰ together. Measured once; against footnote ⁹ 3.9 instructions a row fewer safe and 1.9 fewer optimized at 1 unit, 4.0 and 3.8 at 16 units; the same output.

¹² Counted on 2026-12-08 at Nikaia 0.0.1688 (4779a06f6) the way `brc.nika` builds and runs it, after a `par_fold` whose item always consumes input leaves out the zero-progress guard, a compare and a branch an item (winnow-grammar `may_be_empty`, pinned at its main 3a1f20e; #3345). Against the rows of footnote ¹¹, counted again just before at the pin 8fdaf9c (the same figures): 2.5 instructions a row fewer optimized and 2.6 fewer safe at 1 unit, one conditional branch a row fewer; at 16 units 1.5 more in both modes, the branch count the same, though the guard is gone from the loop there too: LLVM lays the 16-unit loop out otherwise. The same output.

¹³ Counted on 2026-12-09 at develop 016abe224 the way `brc.nika` builds and runs it, with winnow-grammar pinned at its main c4833cf: an edge search that may stop short of its byte is no longer taken for an exact one (#75), a sink keeps room for up to 64 KiB (#78), and a fold's loop holds fewer registers (#79). Against the pin 3a1f20e of footnote ¹², counted again just before at the same commit: 0.9 instructions a row fewer optimized and 0.8 more safe at 1 unit, 7.8 fewer optimized and 8.1 fewer safe at 16 units, where the 1.5 a row the guard's removal had cost (#3504) are back and more. The overflow-checks-off row was not counted again. The same output.

¹⁴ Counted on 2026-12-09 on develop after 016abe224's pin, built and run the way `brc.nika` does it, after `examples/1brc.nika` reads the mapped file as `Bytes`: the grammar hands each name over with `bytes(...)` as a slice of the input, unchecked, `std`'s map hashes and compares such a byte-run key the way it does a text key (`runtime/hash.nika`, `fx_slice`), and a name is checked as UTF-8 once per station, where `main` prints it (`text()`), not once per row; a name that is not UTF-8 still stops the program. Against the rows of footnote ¹³, counted again just before (the same figures): 5.2 instructions a row fewer optimized and 5.9 fewer safe at 1 unit, 5.0 and 4.6 at 16 units; the same output. The program is 13 tokens longer. The overflow-checks-off row was not counted again.

lehuyduc's rows and the daily history (`brc.nika --tsv`, 200 000 rows; #3470): lehuyduc's program disagrees with `naive` at 200 000 rows, natively as under callgrind, with or without `--trace-children`, at every build (`v3`, `v3-1`, `authors`), on one station: `Zenxanmivik=-40.0/5.9/50.0` where `naive` prints `6.0`. Its mean is 26894 tenths over 452 rows, exactly 5.95, a tie that the official rounding (`naive`'s, the Java baseline's `Math.round`) takes toward +infinity; lehuyduc computes `std::round((double)sum / 10.0 / cnt * 10.0)`, and the division lands just below 59.5, so it rounds down. Neither valgrind nor the fork is at fault, and the 1 000 000-row input of the table above holds no such tie. In `--tsv` a foreign program (`ai1`, `ai2`, `human-*`) that disagrees is left out of the rows with a `SKIP:` line on standard error, so the history has no `human-lehuyduc` row at 200 000 rows; a Nikaia program or `naive` that disagrees still stops the run.

**Safe against optimized.** In the safe mode the emitted Rust holds no
`unsafe`; every check of the row stays, each a compare and a branch: the
word and vector loads from the input, the table's indexes, and each `+` and
`-`. `fast.nika` then runs 145.0 instructions a row at 16 units against 94.3
optimized, 2 % fewer than AI variant 2 (147.4, `unsafe` Rust) and 5 % fewer
than sheplu's `v12_pairs` (152.2, no `unsafe` on x86-64), 10 % more than
beowolx (131.3, `unsafe` Rust); at `x86-64-v3` 138.0 against 88.3. The
mispredictions stay at 0.14 at 16 units: the checks are never taken.
`1brc.nika` is the same in both modes within 4 instructions at 16 units
(166.9 safe, 163.8 optimized) and 3 at 1 unit (160.7, 157.7): the checks
the optimized build drops there are few. Everywhere below, a Nikaia program without a
mode is the optimized one.

The naive programs: Nikaia's is a third shorter and runs about 40 % of the
instructions at both settings, from the same algorithm (below). Both read the
temperature's digits as bytes; read as scalars, `naive.nika` ran 412.8 and
401.4 a row, with 0.8 more mispredictions.

Against AI variant 1, Nikaia runs 42 % fewer instructions at 1 unit and 48 %
fewer at 16 units, where AI variant 1 leaves its table's entry out of line.
The mispredictions are under half of AI variant 1's at both settings. Nikaia's program is a
quarter fewer tokens, with UTF-8 and every overflow checked
or proved; the same file also runs on every core. The temperature's checks are
proved (ADR-314), and so are the counter's, `count += 1` and the merge's
`count += other.count`, from the input's length (ADR-367): the counter is one
`incq`. What is left is `sum += temp`, one `jo` after its `add`; the build
without it runs one branch fewer a row at both settings and the same
instructions within one, laid out differently.

The mispredictions depend on where the code lies, the instructions do not:
callgrind's simulated predictor is indexed by address. Every build of
`1brc.nika` in the table stays at 1.01 to 1.13, under half of
AI variant 1's 3.6 to 3.7.

AI variant 2 runs 10 % fewer instructions than `1brc.nika` at 16 units and
7 % fewer at 1 unit, and 0.38 mispredictions against 1.01 to 1.13, in 2.8 times its
tokens, with `unsafe`, target-specific intrinsics and no UTF-8 check.

`fast.nika` runs 36 % fewer instructions than AI variant 2 at both unit
counts and 32 % fewer at `x86-64-v3`, and mispredicts well under half as
often (0.14 against 0.38 a row; 0.14 against 0.27 at `x86-64-v3`). It is 10 %
fewer tokens, with every index and overflow checked or proved, and a row
without a `.` where the temperature's shape puts one stops the program.
Where the difference lies is below.

**Instructions bought for fewer mispredictions.** A mispredicted branch
costs a current core some 15 to 20 cycles, in which it could have run about
50 instructions, so `fast.nika` trades a few instructions for a branch where
the branch's outcome varies with the input:

* Its name's two words are cut to the name without a branch, each by a
  mask looked up by the name's length in a table of 101 words computed
  while the program is built (`comptime FIRST`, `SECOND`): a load and an
  `and` a word. Cut by its length with two branches (`len <= 8`,
  `len < 16`) the program ran 6.0 instructions a row fewer at 16 units and
  1.9 fewer at `x86-64-v3` than with `low_bits` at 0.0.1185, but
  mispredicted 0.68 times a row instead of 0.14: the length of the names
  varies. `low_bits` itself, a shift, a mask and a select on the count a
  word at `x86-64` and a clamp and a `bzhi` at `x86-64-v3`, cost 11.0
  instructions a row more than the masks at `x86-64` and 4.0 to 5.0 more
  at `x86-64-v3`.
* It looks for each `;` in the 32 bytes from its row's start, with
  `simd::Fixed[u8, 32]` (`simd::load`, `eq`, `first()`, ADR-377), rather
  than taking the next bit of a 64-byte block's mask (`find_all`'s default),
  whose loop exit is mispredicted where a block's separators run out (0.25 a
  row at 0.0.1178). A row is about 14 bytes, so the `;` is almost always in
  the first 32, and that test is predicted. Each load is proved inside the
  input, with no `unsafe`: the row starts before `stop`, `MARGIN` bytes
  before the end, and a guard on the input (`panic` past 100 bytes) bounds
  the name.
  `find_all`'s `Scan::AfterHit` searches the same way inside `std`, but its
  iterator keeps its position in a field, and Rust cannot tell LLVM that
  `at <= len` holds from one call to the next without an `unsafe` assume; it
  cost 5.0 instructions a row more at `x86-64-v3` and 9.0 at `x86-64`.

**Why `fast-unsafe.nika` exists.** It is not there to show that Nikaia is
cleverer than the people who wrote the fastest Rust programs; it uses their
tricks. It is there to show that the language reaches as far: that every
optimisation close to the hardware a tuned Rust program makes - a search a
block at a time, a name read as words, a branch-free parse, an instruction
chosen by the CPU level, claims about the input the compiler may believe -
can be written in Nikaia, and where a claim is needed, with one `assume` the
reader sees, not with `unsafe` spread through the program. `fast.nika` beside
it shows how much of that the prover already makes safe.

`fast-unsafe.nika`, its assumes believed, runs 8 % fewer instructions than
`fast.nika` at 1 and at 16 units, 12 % fewer at `x86-64-v3`, and 41 %
fewer than AI variant 2: its assumes drop
the checks `fast.nika` still makes (the table below), the `.` guard as
well, and the ranges they state let LLVM simplify the temperature's
arithmetic. With every check of the row's
update proved, the compiler writes the slot's sum and count before the two
`if`s on its minimum and maximum (ADR-379), so each is one instruction that
adds into memory; `fast.nika`'s sum is not proved and stays where it is
written. At `x86-64-v3` it hashes the
name's two words with two `crc32` instructions instead of a multiply.
Against beowolx at one thread it runs 35 % fewer instructions at 1 unit and
33 % fewer at 16, with under a third of its mispredictions (0.14 against
0.47 at 1 unit, 0.15 against 0.48 at 16), in a
sixth of its tokens. At `x86-64-v3` it runs 79.0 against
beowolx's 93.4 on four threads at 1 unit, and 79.1 against 91.5 at 16 units,
14 % fewer (counted by hand on one thread: 91.0); it mispredicts less than
half as often there (0.14 against 0.30 at 16 units, 0.14 against 0.69 at 1 unit).
beowolx parses two rows' temperatures in one AVX2 vector; written so in
`fast-unsafe.nika` with `core::arch` intrinsics, that saved 1.6
instructions a row (ADR-377 D8, at 0.0.1166).

sheplu's `v12_pairs` is the fastest of its stages that builds on x86-64; the
later ones search with NEON, and by its own clock on an Apple M5 its fastest,
`v22_prefix`, takes 6 % less time than `v12_pairs`. On x86-64 the code
it runs has no `unsafe` (its library's are the NEON intrinsics and an
`mmap` it does not call), so it is `fast.nika`'s like for like among the
human programs. At one thread
`fast-unsafe.nika` runs 41 % fewer instructions than it at 1 unit and 42 %
fewer at 16, `fast.nika` 36 % and 37 % fewer, with about a quarter of its
mispredictions (0.14 against 0.54 to 0.73). At `x86-64-v3` `fast-unsafe.nika`
runs 79.1 against its 131.3 at 16 units, 40 % fewer. sheplu's program is
tuned for aarch64 on an Apple M5; what it does there is not counted here.

lehuyduc's `1brc-simd`, in C++ with AVX2 throughout, is the closest: at
`x86-64-v3` on one thread it runs 81.5 instructions a row against
`fast-unsafe.nika`'s 79.1, 3 % more, and 86.6 on four threads; `fast.nika` runs 89.9. It
mispredicts three times as often as either Nikaia program (0.45 to 0.48
against 0.14), in 5412 tokens, 2.7 times `fast-unsafe.nika`'s.

## Where Nikaia's instructions go

Callgrind's attribution per row for `1brc.nika`'s optimized row **at 16 units**
as counted at 0.0.1194 (208.8), built again with `debug = 1` (line tables) to
have one: its instructions and its mispredictions were the table's then. Since
0.0.1637 the search for the `;` and the line's end looks at a field's first 16
bytes inline (²), which moved instructions out of the `memchr` and runtime rows. Each instruction goes to the innermost crate it
was inlined from that is not `core`, `alloc` or `std` (by `addr2line -i`);
what `core` inlines into the generated rule is its own row.

| | instructions | mispredictions |
|---|---:|---:|
| the byte reads, cuts, digit tests and arithmetic `core` inlines into the generated rules | 42.4 | 0.26 |
| the grammar's runtime (`winnow-grammar` 21.0, `winnow` 9.0) | 30.0 | 0.00 |
| the hash table's probe (`hashbrown`, inlined into the fold through `std`'s map) | 27.6 | 0.05 |
| finding the `;` and the line's end (`memchr`, with its SIMD intrinsics) | 27.0 | 0.00 |
| hashing a name (`nikaia-std`'s byte hash, inline up to 16 bytes) | 25.9 | 0.49 |
| the generated rules and actions, the stats' update among them | 25.6 | 0.01 |
| comparing a name with the one in the table (`std`'s map: by words, the query's read once, a search per length class; no `memcmp`) | 16.3 | 0.11 |
| the UTF-8 check (`simdutf8`; gone since ¹⁴) | 10.3 | 0.09 |
| the rest: start-up, the output | 3.7 | 0.03 |

The AI variants are one function after inlining, so callgrind cannot split
them the same way.

## Where `fast.nika` differs from AI variant 2

**A station's first row is `@inline(never)`** (ADR-370): `claim`, which
copies the name into the table once per station, stands out of the loop that
runs once per row. Left inline, its allocation and copy keep values alive
across the probe, and the loop stores and reloads them on the stack: 160
stack accesses in `run` against 121 without it, 7.7 instructions a row at 1
unit and 6.7 at 16. The same split without the attribute counts exactly what
the code before it did, since LLVM inlines it back; `@inline(always)` on
`slot_of`, inlined already, changes nothing. The two tables below were
counted before `claim` moved out, at 173.3 instructions a row.

Callgrind's attribution per row at 16 units, `x86-64`, by the instructions of
each building block in the hot loop (both loops are one function after
inlining, so the blocks are address ranges of it, read off the disassembly).

| | `fast.nika` | `ai2.rs` |
|---|---:|---:|
| finding the `;` and stepping to the next row | 24.0 | 19.8 |
| the name's two words, cut to its length | 27.1 | 28.0 |
| the temperature, values kept on the stack among them | 50.0 | 26.0 |
| the hash | 9.0 | 13.0 |
| the table's probe, the name compared (`memcmp` included) | 39.4 | 43.2 |
| the stats' update | 20.0 | 14.0 |
| the rest: start-up, the output | 3.8 | 3.4 |

`fast.nika` compares a name of up to sixteen bytes as its two words and calls
`memcmp` only for a longer one; AI variant 2 calls it for every row (19.7 a
row). What `fast.nika` runs more is checks and what they cost around them:
each word read tests its position (three a row, two or three branches each),
the temperature's `.` is tested once (`28 - dot` and the shift by it are
then proved, ADR-prover-walk-v1 D6), the slice of a
long name is computed and tested every row though only a long name uses it,
the table's index is tested, and six additions test for overflow. The
values the checks keep alive are stored on the stack and read back. Its mispredictions, 0.14 a row
against AI variant 2's 0.38, are low because neither the name's cut nor the
search for the `;` branches on the input (above).

What each check costs, at 16 units, `x86-64`: the lowered Rust of `fast.nika`
edited by hand to drop exactly that check (an unchecked read, `wrapping_*`,
`get_unchecked`), built the same way, its output compared with `naive`'s and
counted, before #714's steps (163.6 a row then). Since, `fast.nika` states
`Table`'s rule `slots.len() == SLOTS` (ADR-369; no method can break it, so it
is checked only where `table()` builds it), `stop > 0 && stop <= buf.len() -
MARGIN` once per `run`, and `0 <= len <= 100` once per row; with
`prove-through-loops` the probe's index, the word reads at `pos` and `pos +
8`, `sep - pos`, `sep + 1`'s word read, `8 * len` and its shift and `sep + 4 +
(dot >> 3)` are proved, and the table has one multiply for its hash: 125.7 a
row. Since, `slot_of`'s postcondition proves the table's index in `run`'s
update, its precondition the long name's cut of `buf`, and the walk proves the
temperature's `- signed`; each row's index is written through the proved place
(the write already had no check left in the binary: LLVM had taken it from the
inlined postcondition). What a row still checks, and what proving it needs:

| check | what proving it needs |
|---|---|
| `sum += v`, `count += 1` in `run`, the only overflow tests left in the loop (with them off, 113.8 a row instead of 115.8 at 1 unit; 116.0 either way at 16 units, laid out differently) | ADR-361 D11's summary of a slot's field, carried across the `Par::fold` (ADR-367). Not enough as decided: a turn here is a piece, not a row, and `count` grows inside `run`'s loop; and `|sum|` at most 1023 times the rows of an input below 2^60 does not fit an `i64` without ADR-367 D4's length test before the fold |
| the long name's cut of the slot's `name`, `self.slots[at].name[0..<len]` in `slot_of` (a long name only) | a fact of a field of an indexed element (#384): `name.len() == len` for every slot, D11's summary |

## Where `naive.nika` differs from `naive.rs`

Callgrind's attribution per row at 16 units, by function, from an earlier
version (`naive.nika` at 544.8 a row, before its `;` search used `memchr` and
its digits were read as bytes). `naive.nika`'s loop
has the table's entry inlined into it, so there its instructions are split by
the crate they were inlined from, as above (built again with `debug = 1`, the
same count as the table's).

| | `naive.nika` | `naive.rs` |
|---|---:|---:|
| finding the line's end (`memchr`) | 147.7 | 147.7 |
| finding the `;` (`CharSearcher`); `naive.rs` also finds the `.` | 163.7 | 247.6 |
| `CharSearcher`'s `memcmp` of the one-byte pattern it found | 20.1 | 30.0 |
| hashing a name: Fx in Nikaia's `std`, SipHash in Rust's default | 24.1 | 185.3 |
| the hash table's entry | 28.4 | 74.8 |
| comparing a name with the one in the table: by words in Nikaia's `std`, `memcmp` in Rust | 13.4 | 19.6 |
| the loop: cutting, the digits, the stats | 137.2 | 116.3 |
| the UTF-8 check: `simdutf8`, `str::from_utf8` | 10.3 | 35.5 |

The same algorithm on both sides; what differs is the default each language
chose: the hasher, the UTF-8 check, and Nikaia's one-character pattern as a
`char` (#617).

## What is left to build

| what | where | issue |
|---|---|---|
| the sum's check, proved below a length checked once before the fold (ADR-367 D4; the count's is proved); one branch a row, no instruction in today's layout | the prover, the lowering | [#432](https://github.com/Nikaia-Foundation/Nikaia/issues/432) |
| the names checked as UTF-8 only where they are new: `1brc.nika` no longer checks the whole file (¹⁴: the grammar reads `Bytes`, ADR-grammar-input-v1, #422, and the map is keyed by the byte runs; each station's name is checked where it is printed). What is not built is a key checked on a miss as it goes into the map, so that the keys are text (ADR-grammar-input-v1 D5), and maybe a type for text not yet checked | language, `winnow-grammar`, `std` | [#664](https://github.com/Nikaia-Foundation/Nikaia/issues/664) |

## Why two AI variants

AI variant 1 shows the state after one request: an AI assistant asked once for
an optimised solution. AI variant 2 is the same assistant after several rounds
of research and improvement, each round measured with callgrind. The gap
between them in the table - 147.4 instructions a row against 270.9 and 312.4,
0.38 mispredictions against 3.70 and 3.61 - shows that today an AI-written
program is not optimal from one prompt: it needs iterations, review and
measurement, as Nikaia itself is built in many rounds. That is why Nikaia
leaves to its compiler what would otherwise cost rounds of prompting and
fixing. This describes the state at the time of writing; whether stronger
models change it is left open.

## What this does not claim

Nothing about the 1BRC leaderboard. The entries there are SWAR over raw bytes,
hash tables sized to the key count with the keys stored inline, no UTF-8
anywhere, and every core. AI variant 1 is a single-threaded, readable version
of that idea and stops short of it; AI variant 2 goes most of the way, still on
one core, and `fast.nika` takes its building blocks as far as `std` has them,
counted on one core too. The questions this bench answers are whether a
grammar that describes the file costs you the loop a specialist writes, and
what that loop costs when it is written in Nikaia. Nothing here is a time:
the counts say how much work each program does, not how fast it runs on a
given machine, and `fast.nika` on every core is checked for its output only.

## The files

* `src/bin/naive.rs`, `src/bin/ai1.rs`, `src/bin/ai2.rs` - the three Rust
  programs, each a binary of its own.
* `naive.nika` - the naive Nikaia program; `examples/1brc.nika` is the other.
* `fast.nika` - the Nikaia program written for speed, against `ai2.rs`.
* `src/bin/gen.rs` - the input: `gen <rows> <file>`.
* `brc.nika` - builds everything, checks the outputs agree, counts, prints the
  table, or with `--tsv` the rows of the daily history (`tools/bench-history.nika`).
