# The Benchmarks Game: Nikaia against the fastest Rust

Programs of the [Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/),
each written for speed on both sides, plus the `json` package against
`serde_json`. A safe program has no `unsafe` in its own source: Nikaia's
default build drops only the checks the compiler proves
(ADR-prover-checks-v1 D11). An unsafe program may use `unsafe`, in Nikaia an
`assume` (ADR-376) that lets the build drop a check it could not prove. So
each problem has two rows: safe Nikaia (`speed.nika`) against the fastest
Rust entry published with no `unsafe` (`rust-safe-N.rs`), and unsafe Nikaia
(`speed-unsafe.nika`, else `speed.nika` again: no unsafe needed) against the
fastest entry published (`rust-N.rs`), both as published on 2026-11-16 and
2026-12-08, not Rust programs written here. Where the fastest entry is safe,
one file serves both rows. The one exception is k-nucleotide: its entries #7
and #6 link unmaintained crates (tokio-threadpool 0.1, fxhash; #2806), so it
is counted against the fastest entry that does not, Rust #3 (2.57 s, 2.79 s
and 3.28 s on the game's machine), which is safe. The Rust entries are
copied unchanged, with their header, the link to the entry and its revised
BSD licence.

```sh
nikaia run benches/game/game.nika             # every problem, the table below
nikaia run benches/game/game.nika -- n-body   # one
nikaia run benches/game/game.nika -- json     # json-small, -large, -deep
```

## The programs

| problem | what it exercises | safe Nikaia | unsafe Nikaia | fastest safe Rust entry | fastest Rust entry |
|---|---|---|---|---|---|
| n-body | floats in a tight loop | [`speed.nika`](n-body/speed.nika): `simd::Fixed[f64, 4]` | no unsafe needed | [Rust #3](n-body/rust-safe-3.rs) | [Rust #9](n-body/rust-9.rs) |
| spectral-norm | floats, nested loops, calls | [`speed.nika`](spectral-norm/speed.nika): `simd::Fixed[f64, 2]` | no unsafe needed | [Rust #5](spectral-norm/rust-safe-5.rs), threads | [Rust #6](spectral-norm/rust-6.rs), threads |
| fannkuch-redux | small arrays, permutations | [`speed.nika`](fannkuch-redux/speed.nika): arrays of 16, no allocation | [`speed-unsafe.nika`](fannkuch-redux/speed-unsafe.nika): one `assume` on the flip table's index | [Rust #4](fannkuch-redux/rust-safe-4.rs), threads | [Rust #6](fannkuch-redux/rust-6.rs), threads |
| binary-trees | many short-lived small objects | [`main.nika`](binary-trees/main.nika): a recursive enum; the faster form is an arena, which Nikaia does not offer | no unsafe needed | [Rust #5](binary-trees/rust-5.rs), the fastest entry, safe | the same |
| fasta | generated text, a random generator, output | [`speed.nika`](fasta/speed.nika): a letter table, `Bytes` written a block at a time | [`speed-unsafe.nika`](fasta/speed-unsafe.nika): one `assume` on the letter table's index | [Rust #9](fasta/rust-safe-9.rs), held to one core | [Rust #7](fasta/rust-7.rs), held to one core |
| k-nucleotide | hash maps keyed by short text | [`speed.nika`](k-nucleotide/speed.nika): two-bit codes as `u64` keys | no unsafe needed | [Rust #3](k-nucleotide/rust-3.rs), threads: the fastest entry without an unmaintained crate, safe | the same |
| reverse-complement | large byte buffers, table lookup | [`speed.nika`](reverse-complement/speed.nika): in place, `std::simd` load, lookup and store | no unsafe needed | [Rust #2](reverse-complement/rust-safe-2.rs), threads | [Rust #1](reverse-complement/rust-1.rs), threads |
| json | reading and writing JSON | [`json/tree/src/main.nika`](json/tree/src/main.nika) | no unsafe needed | none: `serde_json`'s own source uses `unsafe` | [`serde_json`](json/rust-tree.rs), [its own README](json/README.md) |

Not here yet: mandelbrot, whose binary image output waits for its program
(#1616; `print` of `Bytes`, ADR-019 D7, is built since); regex-redux, which
needs a regex package; pidigits, which needs integers of any size.

## How it is measured

By [`docs/measuring.md`](../../docs/measuring.md):

* **Counts, not a clock.** Instructions and mispredicted branches
  (`valgrind --tool=callgrind --branch-sim=yes`, conditional and indirect)
  over the whole process, divided by the problem's unit (a step, a node, a
  letter). A count does not move from one run to the next.
* **Builds.** Each program is a binary of its own. The Rust entry is built as
  the game builds it: `opt-level = 3`, one codegen unit, its `target-cpu`.
  The Nikaia program with the same `opt-level` and unit count at
  `x86-64-v3`, the least level that holds the game's `ivybridge`, with
  overflow checks off, as the Rust entry is built.
* **The same output.** Every program of a problem prints the same bytes, or
  the run stops. Long outputs are compared and shown by
  their md5.
* **Sizes.** Chosen so that one callgrind run stays under about a minute;
  each is in the table's head. fasta's output at 2500000 is the input of
  reverse-complement, at 250000 the input of k-nucleotide.
* **Threads.** callgrind runs one thread at a time and counts them all. An
  entry on threads is counted as it is. fasta's entry waits by spinning, which callgrind counts
  instead of the work, so it runs on one core.
* **Standard input.** Nikaia programs that read it run with
  `io-method = "blocking"`, since valgrind 3.22 hangs on the `io_uring` wait.
* **Tokens and `unsafe`.** Each program's length by `scripts/tokens.nika`,
  the same rule for both languages, and its `unsafe` blocks: the word
  outside `//` comments, a Rust `unsafe fn` or `unsafe impl` counted as one.

## The table

Counted on 2026-12-08 with Nikaia 0.0.1685 and rustc 1.97.0 on an Intel Xeon
at 2.30 GHz, the Rust entries built against the `Cargo.lock` of the commit
this table came with (#3476). `nikaia run benches/game/game.nika` prints
it. Every program is built with overflow checks off, Nikaia at
`--cpu=x86-64-v3` with its default build, Rust at its entry's `target-cpu`.
Each row gives instructions and mispredicted branches per unit, each
program's tokens and its `unsafe` blocks; the last column divides the Nikaia
program's instructions by the Rust program's. The safe row counts against
the fastest Rust entry with no `unsafe`, the unsafe row against the fastest
entry.

| problem | run, unit | output, the same for every program |
|---|---|---|
| n-body | `n-body 1000000`, a step | `-0.169075164` `-0.169086185` |
| spectral-norm | `spectral-norm 1000`, a matrix entry | `1.274224148` |
| fannkuch-redux | `fannkuch-redux 10`, a permutation | `73196` `Pfannkuchen(10) = 38` |
| binary-trees | `binary-trees 16`, a tree node | the game's lines for depth 16 |
| fasta | `fasta 2500000`, a letter | md5 `daf1153fded2bb87f2aa03d03990937f` |
| k-nucleotide | fasta 250000's output on standard input, a letter of section THREE | the game's frequencies and counts |
| reverse-complement | fasta 2500000's output on standard input, a letter | md5 `ce5a95c777fd3fe04a62294e69b231e9` |
| json-small | `input.nika small` on standard input (1,046 bytes), a byte | md5 `b4abe7cc43bddbec2274cdb58c59c4c1` |
| json-large | `input.nika large` (10,000,080 bytes), a byte | md5 `4bfb653cbee186e71e901b53dad9a32f` |
| json-deep | `input.nika deep` (819,202 bytes), a byte | md5 `fcbb04950b38a0639d7dd636003ecf9e` |

| problem | row | Nikaia program | tokens | `unsafe` | instructions | mispredicted | Rust program | tokens | `unsafe` | instructions | mispredicted | Nikaia / Rust |
|---|---|---|---:|---:|---:|---:|---|---:|---:|---:|---:|---:|
| n-body | safe | `speed.nika` | 1164 | 0 | 249.4 | 0.008 | Rust #3 | 1211 | 0 | 274.4 | 0.008 | 0.91 |
| n-body | unsafe | `speed.nika`, no unsafe needed | 1164 | 0 | 249.4 | 0.008 | Rust #9 | 1768 | 5 | 196.4 | 0.008 | 1.27 |
| spectral-norm | safe | `speed.nika` | 792 | 0 | 8.0 | 0.001 | Rust #5 | 974 | 0 | 16.4 | 0.001 | 0.49 |
| spectral-norm | unsafe | `speed.nika`, no unsafe needed | 792 | 0 | 8.0 | 0.001 | Rust #6 | 1012 | 7 | 10.0 | 0.001 | 0.80 |
| fannkuch-redux | safe | `speed.nika` | 967 | 0 | 104.4 | 2.012 | Rust #4 | 714 | 0 | 218.8 | 5.558 | 0.48 |
| fannkuch-redux | unsafe | `speed-unsafe.nika` | 981 | 1 | 92.2 | 1.873 | Rust #6 | 954 | 4 | 81.5 | 1.795 | 1.13 |
| binary-trees | safe | `main.nika` | 237 | 0 | 144.4 | 0.833 | Rust #5 | 502 | 0 | 43.3 | 0.481 | 3.34 |
| binary-trees | unsafe | `main.nika`, no unsafe needed | 237 | 0 | 144.4 | 0.833 | Rust #5 | 502 | 0 | 43.3 | 0.481 | 3.34 |
| fasta | safe | `speed.nika` | 773 | 0 | 19.1 | 0.015 | Rust #9 | 1487 | 0 | 42.8 | 0.831 | 0.45 |
| fasta | unsafe | `speed-unsafe.nika` | 790 | 1 | 15.9 | 0.015 | Rust #7 | 1895 | 1 | 25.7 | 0.014 | 0.62 |
| k-nucleotide | safe | `speed.nika` | 624 | 0 | 279.7 | 0.174 | Rust #3 | 1201 | 0 | 304.8 | 0.212 | 0.92 |
| k-nucleotide | unsafe | `speed.nika`, no unsafe needed | 624 | 0 | 279.7 | 0.174 | Rust #3 | 1201 | 0 | 304.8 | 0.212 | 0.92 |
| reverse-complement | safe | `speed.nika` | 907 | 0 | 8.1 | 0.006 | Rust #2 | 1073 | 0 | 7.7 | 0.015 | 1.06 |
| reverse-complement | unsafe | `speed.nika`, no unsafe needed | 907 | 0 | 8.1 | 0.006 | Rust #1 | 1966 | 4 | 1.9 | 0.000 | 4.20 |
| json-small | safe | `main.nika` | 55 | 0 | 553.6 | 10.540 | none: serde_json's own source uses `unsafe` | | | | | none |
| json-small | unsafe | `main.nika`, no unsafe needed | 55 | 0 | 553.6 | 10.540 | serde_json 1 (`preserve_order`, `arbitrary_precision`) | 148 | 0 | 496.9 | 8.815 | 1.11 |
| json-large | safe | `main.nika` | 55 | 0 | 82.2 | 0.846 | none: serde_json's own source uses `unsafe` | | | | | none |
| json-large | unsafe | `main.nika`, no unsafe needed | 55 | 0 | 82.2 | 0.846 | serde_json 1 (`preserve_order`, `arbitrary_precision`) | 148 | 0 | 136.6 | 1.040 | 0.60 |
| json-deep | safe | `main.nika` | 55 | 0 | 184.4 | 0.565 | none: serde_json's own source uses `unsafe` | | | | | none |
| json-deep | unsafe | `main.nika`, no unsafe needed | 55 | 0 | 184.4 | 0.565 | serde_json 1 (`preserve_order`, `arbitrary_precision`) | 148 | 0 | 382.4 | 0.900 | 0.48 |

## Where Nikaia is behind

Each loss is quoted with a control where the entry's algorithm differs: the
Nikaia program's own algorithm written in plain Rust and counted beside it,
which separates the entry's algorithm from what Nikaia's code costs.

The causes below come from `callgrind_annotate` and `objdump` in the run
that added each problem. Its commit message holds the attribution. Where a
figure has moved since, the paragraph says so.

* **n-body**, 0.91x the safe Rust #3 and 1.27x Rust #9 (2026-12-08). The
  gap to #9 has not been attributed yet.
* **spectral-norm**, 0.49x the safe Rust #5 and 0.80x Rust #6 (2026-12-08):
  no loss.
* **fannkuch-redux**, 0.48x the safe Rust #4, and 1.13x Rust #6 for
  `speed-unsafe.nika` (1.28x for the safe `speed.nika`; 2026-12-08). The
  unsafe program's one `assume` claims the flip table's index is in range,
  which drops its bounds check (about 12 % fewer instructions). Both
  programs hold the permutation in one `simd::Fixed[u8, 16]` and flips a
  prefix with one `lookup` whose indices a table picks by the first item
  (ADR-377 D10), as Rust #6's `pshufb` does (re-counted on 2026-11-22 with
  Nikaia 0.0.1545: 215.6 before). At `x86-64`, a level without SSSE3, the
  lookup would go byte by byte (11.38x on 2026-12-08), so there the program
  asks `target::has` and flips an array of bytes item by item: 2.25x (the
  speed rows re-counted on 2026-12-08 with Nikaia 0.0.1684, #3472).
* **binary-trees**, 3.34x on both rows, Rust #5 being safe (2026-12-08;
  3.37x re-counted on 2026-11-21 with Nikaia 0.0.1517;
  5.75x before). Each node's box is built in the task's block (ADR-327 D16,
  D17), `main`'s here, so `malloc` and `free` are no longer counted (71 % of
  the instructions before). The block's own cut and free are now about 80 %:
  37 % building a box (`Boxed::at`), 25 % dropping one, and 18 % freeing a
  box in a segment of the chain beyond the current one (`give_chained`),
  which the long-lived tree and each tree larger than a segment make common.
  Rust #5 bumps a pointer in a `bumpalo` arena and frees each tree whole,
  without a count per page. The same boxed tree in plain Rust counted 197.1
  a node when binary-trees was added, so Nikaia is now below it.
* **fasta**, no loss: 0.45x the safe Rust #9 and 0.62x Rust #7 for
  `speed-unsafe.nika` (2026-12-08), whose one `assume` claims the drawn
  index is in the letter table, about 17 % fewer instructions than the safe
  `speed.nika`.
* **k-nucleotide**, 0.92x Rust #3 on both rows, #3 being safe
  (2026-12-08; against Rust #3 since 2026-11-23). The input is the one fasta wrote
  for the run, so both programs trust standard input (`[trust] stdin = true`,
  ADR-trust-v1 D1) and
  their maps take the fast hash, as Rust's foldhash is; with the keyed
  SipHash-1-3 of untrusted input the program counted 3.14x. The program
  fell from 1.12x to 0.94x when `count` refused `k < 1` as well: only then is
  `k - 1` a valid index, and the compiler drops the bounds check on each
  letter's read.
* **reverse-complement**, 1.06x the safe Rust #2 and 4.20x Rust #1
  (2026-12-08). The program works like the entry: it loads sixteen letters
  with `simd::load`, complements them by two `lookup_or_zero` in tables of
  sixteen, reverses them with a constant `shuffle` and writes them back with
  `simd::store` (ADR-377 D10, D14), each cut proved, so no check is left in
  the loop. At `x86-64` the lookup has no `pshufb` (SSSE3) and runs a lane
  at a time, with a branch for each lane past the table: 20.7 a letter and
  0.58 mispredicted, against 10.6 for the table of 256 bytes it replaced.
  What is left of the gap: the entry finds headers with `memchr`, while the
  speed program looks for `>` a byte at a time, since a `Vec[u8]` has no
  `find`.
* **json**, 1.11x serde_json on the small input, 0.60x and 0.48x on the
  large and deep ones (2026-12-08, the unsafe row: serde_json's own source
  uses `unsafe`, so the safe row has no Rust to count against). The two causes the first count found, the path text
  of every value built while reading and text copied a character at a time,
  are gone since *json builds a value's path only when reading fails* and
  *json reads the input's bytes in place and cuts numbers and strings from
  it*; [json/README.md](json/README.md) has the table.
