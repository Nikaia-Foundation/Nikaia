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
is counted against the fastest entry that does not, Rust #3, which is safe. The Rust entries are
copied unchanged, with their header, the link to the entry and its revised
BSD licence.

This file holds the programs and the method, not the figures, so that
nothing in it goes stale. The figures are on the
[performance page](https://nikaia-lang.org/research/performance/), counted
again each day on the newest tested state (`game.nika -- --tsv`,
`tools/bench-history.nika`), as a chart and a table.

```sh
nikaia run benches/game/game.nika             # every problem, the table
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
  each is in the table of the runs below. fasta's output at 2500000 is the input of
  reverse-complement, at 250000 the input of k-nucleotide.
* **Threads.** callgrind runs one thread at a time and counts them all. An
  entry on threads is counted as it is. fasta's entry waits by spinning, which callgrind counts
  instead of the work, so it runs on one core.
* **Standard input.** Nikaia programs that read it run with
  `io-method = "blocking"`, since valgrind 3.22 hangs on the `io_uring` wait.
* **Tokens and `unsafe`.** Each program's length by `scripts/tokens.nika`,
  the same rule for both languages, and its `unsafe` blocks: the word
  outside `//` comments, a Rust `unsafe fn` or `unsafe impl` counted as one.

## The runs

`nikaia run benches/game/game.nika` prints the table: per row
instructions and mispredicted branches per unit, each program's tokens and
its `unsafe` blocks, and the Nikaia program's instructions divided by the
Rust program's. Every program is built with overflow checks off, Nikaia at
`--cpu=x86-64-v3` with its default build, Rust at its entry's `target-cpu`,
the Rust entries against the `Cargo.lock` of the commit (#3476). The safe row
counts against the fastest Rust entry with no `unsafe`, the unsafe row
against the fastest entry.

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
