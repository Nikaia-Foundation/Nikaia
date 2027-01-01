# The Benchmarks Game: Nikaia against the fastest Rust

Programs of the [Computer Language Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/),
each written for speed on both sides, plus the `json` package against
`serde_json`. A safe program has no `unsafe` in its own source: Nikaia's
default build drops only the checks the compiler proves
(ADR-prover-checks-v2 D11). An unsafe program may use `unsafe`, in Nikaia an
`assume` (ADR-contracts-v1) that lets the build drop a check it could not prove. So
each problem has two rows: safe Nikaia (`speed.nika`) against the fastest
Rust entry published with no `unsafe` (`rust-safe-N.rs`), and unsafe Nikaia
(`speed-unsafe.nika`, else `speed.nika` again: no unsafe needed) against the
fastest entry published (`rust-N.rs`), both as published on 2026-11-16,
2026-12-08 and (mandelbrot) 2026-12-15, not Rust programs written here.
Where the fastest entry is safe, one file serves both rows. The one exception is k-nucleotide: its entries #7
and #6 link unmaintained crates (tokio-threadpool 0.1, fxhash; #2806), so it
is counted against the fastest entry that does not, Rust #3, which is safe. The Rust entries are
copied unchanged, with their header, the link to the entry and its revised
BSD licence.

Beside Rust, each problem but json is counted against the fastest C (gcc)
and C++ (g++) entry that needs no library beyond the compiler's own
(`c-N.c`, `cpp-N.cpp`; #3744), copied the same way. They rank by the game's
measurements of 2022-05-12, the last its repository mirror on GitHub holds;
mandelbrot's, added later, by the measurements its pages showed on 2026-12-15.
They are a line of their own on the chart and two more ratios in the table,
not the row a Nikaia program is held to. Entries left out for a library:
binary-trees gcc #2 and #3 (apr) and g++ #7 (Boost, oneTBB); fasta g++ #8
(Boost); k-nucleotide gcc #1 (khash), its one C entry, so k-nucleotide has no
C line. binary-trees g++ #4 and fasta g++ #7 failed in that run.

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

| problem | what it exercises | safe Nikaia | unsafe Nikaia | fastest safe Rust entry | fastest Rust entry | fastest C entry | fastest C++ entry |
|---|---|---|---|---|---|---|---|
| n-body | floats in a tight loop | [`speed.nika`](n-body/speed.nika): `simd::Fixed[f64, 4]` | no unsafe needed | [Rust #3](n-body/rust-safe-3.rs) | [Rust #9](n-body/rust-9.rs) | [gcc #9](n-body/c-9.c) | [g++ #0](n-body/cpp-0.cpp) |
| spectral-norm | floats, nested loops, calls | [`speed.nika`](spectral-norm/speed.nika): `simd::Fixed[f64, 2]`, threads (`par_iter` over the row pairs) | no unsafe needed | [Rust #5](spectral-norm/rust-safe-5.rs), threads | [Rust #6](spectral-norm/rust-6.rs), threads | [gcc #6](spectral-norm/c-6.c), OpenMP | [g++ #6](spectral-norm/cpp-6.cpp), OpenMP |
| fannkuch-redux | small arrays, permutations | [`speed.nika`](fannkuch-redux/speed.nika): `simd::Fixed[u8, 16]` lookups by tables computed at the build, the next permutation by vector counts as gcc #6, no allocation, threads (`par_iter` over n (n-1) blocks, one at a time) | no unsafe needed | [Rust #4](fannkuch-redux/rust-safe-4.rs), threads | [Rust #6](fannkuch-redux/rust-6.rs), threads | [gcc #6](fannkuch-redux/c-6.c), threads | [g++ #6](fannkuch-redux/cpp-6.cpp), OpenMP |
| binary-trees | many short-lived small objects | [`main.nika`](binary-trees/main.nika): a recursive enum; the faster form is an arena, which Nikaia does not offer | no unsafe needed | [Rust #5](binary-trees/rust-5.rs), the fastest entry, safe | the same | [gcc #5](binary-trees/c-5.c), threads | [g++ #5](binary-trees/cpp-5.cpp), threads |
| fasta | generated text, a random generator, output | [`speed.nika`](fasta/speed.nika): a letter table, `Bytes` written a block at a time | [`speed-unsafe.nika`](fasta/speed-unsafe.nika): one `assume` on the letter table's index | [Rust #9](fasta/rust-safe-9.rs), held to one core | [Rust #7](fasta/rust-7.rs), held to one core | [gcc #9](fasta/c-9.c) | [g++ #6](fasta/cpp-6.cpp), threads, held to one core |
| k-nucleotide | hash maps keyed by short text | [`speed.nika`](k-nucleotide/speed.nika): section THREE found with one search, its two-bit codes written a line at a time by `extend`, `u64` keys, each map sized ahead for every key it can meet | no unsafe needed | [Rust #3](k-nucleotide/rust-3.rs), threads: the fastest entry without an unmaintained crate, safe | the same | none: gcc #1 needs khash | [g++ #2](k-nucleotide/cpp-2.cpp), threads |
| reverse-complement | large byte buffers, table lookup | [`speed.nika`](reverse-complement/speed.nika): in place, `std::simd` load, lookup and store | no unsafe needed | [Rust #2](reverse-complement/rust-safe-2.rs), threads | [Rust #1](reverse-complement/rust-1.rs), threads | [gcc #7](reverse-complement/c-7.c), threads | [g++ #2](reverse-complement/cpp-2.cpp) |
| mandelbrot | floats, bit packing, byte output | [`speed.nika`](mandelbrot/speed.nika): `simd::Fixed[f64, 8]`, eight pixels a byte, `print` of `Bytes`, threads (`par_iter` over the rows) | no unsafe needed | [Rust #4](mandelbrot/rust-4.rs), threads, the fastest entry, safe | the same | [gcc #6](mandelbrot/c-6.c), OpenMP | [g++ #4](mandelbrot/cpp-4.cpp), threads |
| json | reading and writing JSON | [`json/tree/src/main.nika`](json/tree/src/main.nika) | no unsafe needed | none: `serde_json`'s own source uses `unsafe` | [`serde_json`](json/rust-tree.rs), [its own README](json/README.md) | none | none |

Not here yet: regex-redux, which needs a regex package; pidigits, which needs
integers of any size.

## How it is measured

By [`docs/measuring.md`](../../docs/measuring.md):

* **Counts, not a clock.** Instructions and mispredicted branches
  (`valgrind --tool=callgrind --branch-sim=yes`, conditional and indirect)
  over the whole process, divided by the problem's unit (a step, a node, a
  letter). A count does not move from one run to the next.
* **Builds.** Each program is a binary of its own, each side built as its
  users build it. The Rust entry is built as the game builds it: `opt-level =
  3`, one codegen unit, its `target-cpu`, Cargo's release default, which has
  no overflow checks. It is linked statically with glibc (`-C
  target-feature=+crt-static`), as every Nikaia program is
  ([ADR-static-link-v1](../../docs/specification/adr/adr-static-link-v1.md)),
  so neither side pays the dynamic loader. The Nikaia program is Nikaia's
  default build with the same `opt-level` and unit count at `x86-64-v3`, the
  least level that holds the game's `ivybridge`: it keeps its overflow checks
  but those the compiler proves. The table counts it a second time with
  `RUSTFLAGS="-C overflow-checks=off"`, in the rows labelled `checks off`;
  the daily history and the wall time take the default build alone. A C entry is built as
  the game builds it, `gcc -pipe -Wall -O3 -fomit-frame-pointer
  -march=ivybridge` and its own flags (`-fopenmp`, `-pthread`); a C++ entry
  with `g++ -c -pipe -O3 -fomit-frame-pointer -march=ivybridge`, its
  `-std=` and flags, and linked with its libraries (`-lpthread`, `-fopenmp`).
  Each entry's header holds its build line. They stay linked as the game links
  them, dynamically.
* **The same output.** Every program of a problem prints the same bytes, or
  the run stops. Long outputs are compared and shown by
  their md5.
* **Sizes.** Chosen so that one callgrind run stays under about a minute;
  each is in the table of the runs below. fasta's output at 2500000 is the input of
  reverse-complement, at 250000 the input of k-nucleotide.
* **Threads.** callgrind runs one thread at a time and counts them all. An
  entry on threads is counted as it is. fasta's entry waits by spinning, which callgrind counts
  instead of the work, so it runs on one core; so does its C++ entry, whose
threads take one lock in turn (48 G instructions unpinned, 1.4 G on one
core, the same output).
* **Standard input.** Nikaia programs that read it run with
  `io-method = "blocking"`, since valgrind 3.22 hangs on the `io_uring` wait.
* **Tokens and `unsafe`.** Each program's length by `scripts/tokens.nika`,
  the same rule for both languages, and its `unsafe` blocks: the word
  outside `//` comments, a Rust `unsafe fn` or `unsafe impl` counted as one.

## The runs

`nikaia run benches/game/game.nika` prints the table: per row
instructions and mispredicted branches per unit, each program's tokens and
its `unsafe` blocks, and the Nikaia program's instructions divided by the
Rust program's. The rows `safe` and `unsafe` are Nikaia's default build at
`--cpu=x86-64-v3`, overflow checks on but those the compiler proves; `safe,
checks off` and `unsafe, checks off` are the same programs built without
overflow checks. The Rust entry is the same in both, at its `target-cpu` in
Cargo's release default (no overflow checks), linked statically, against the
`Cargo.lock` of the commit (#3476). The safe rows count against the fastest
Rust entry with no `unsafe`, the unsafe rows against the fastest entry.

| problem | run, unit | output, the same for every program |
|---|---|---|
| n-body | `n-body 1000000`, a step | `-0.169075164` `-0.169086185` |
| spectral-norm | `spectral-norm 1000`, a matrix entry | `1.274224148` |
| fannkuch-redux | `fannkuch-redux 10`, a permutation | `73196` `Pfannkuchen(10) = 38` |
| binary-trees | `binary-trees 16`, a tree node | the game's lines for depth 16 |
| fasta | `fasta 2500000`, a letter | md5 `daf1153fded2bb87f2aa03d03990937f` |
| k-nucleotide | fasta 250000's output on standard input, a letter of section THREE | the game's frequencies and counts |
| reverse-complement | fasta 2500000's output on standard input, a letter | md5 `ce5a95c777fd3fe04a62294e69b231e9` |
| mandelbrot | `mandelbrot 2000`, a pixel | md5 `520440dc03a35e6a4905061229e99a45` (a 2000 by 2000 PBM) |
| json-small | `input.nika small` on standard input (1,046 bytes), a byte | md5 `b4abe7cc43bddbec2274cdb58c59c4c1` |
| json-large | `input.nika large` (10,000,080 bytes), a byte | md5 `4bfb653cbee186e71e901b53dad9a32f` |
| json-deep | `input.nika deep` (819,202 bytes), a byte | md5 `fcbb04950b38a0639d7dd636003ecf9e` |

## Wall time, relative to the fastest

Counts are the trend; a clock is not (`docs/measuring.md`). So time is
shown only as a ratio within one run on one machine: `game.nika -- --time`
runs every program of a problem on the count's input five times, in rounds
of all of them, each round in a shuffled order, and writes the ratio of
each program's median to the least median, in thousandths (1000 = the
fastest). The ratio, not the time, is kept in the history, and the
performance page draws it per problem beside the instructions.

* **Full run.** Every language's entry: once a month, after a compiler's or
  runtime's version changed (`--full-due`, against the versions the last full
  run recorded), or when asked. It is kept as `full.tsv` on the branch
  `bench-history`, and the page draws its ratios as bars.
* **Nightly run.** Nikaia's two programs against the two languages fastest
  in the last full run (a language by its fastest entry, a tie by name); a
  problem the full run lacks times every entry.

Beside the Rust, C and C++ entries above, the full run times the fastest
entry of Go, Java, C#, Ada and Python the game publishes for each problem,
copied unchanged (`go-N.go`, `java-N.java`, `csharp-N.cs`, `ada-N.ada`,
`python-N.py`), each giving the same output as the C and C++ entries. They
are built as the game builds them, with the toolchain on the machine: `go
build`; `javac`; `dotnet build -c Release` for .NET 8 with unsafe blocks
allowed; `gnatmake -O3 -fomit-frame-pointer -march=ivybridge -gnatNp` (after
`gnatchop`); `python3 -OO`. A language whose toolchain is not on the path is
left out of the run and named on standard error.

| problem | Go | Java | C# | Ada | Python |
|---|---|---|---|---|---|
| n-body | #3 | #4 | #9 | #2 | #1 |
| spectral-norm | #4 | #3 | #5 | #4 | #8 |
| fannkuch-redux | #3 | #1 | #8 | #3 | #4 |
| binary-trees | #2 | #7 | #7 | #3 | #5 |
| fasta | #2 | #6 | #5 | #5 | #5 |
| k-nucleotide | #7 | #6 | #6 | #2 | #3 |
| reverse-complement | #5 | #8 | #8 | #2 | #6 |

The languages are those the game ranks fastest after Rust, C and C++, and
whose toolchain the Ubuntu runner has or installs from its own archive.
Left out: Kotlin, which the game's 2022 measurements do not hold, and the
languages with no package there (Julia, Chapel, Swift). Entries left out for
a library: binary-trees Ada #4 (APR), k-nucleotide Java #1 (fastutil) and
k-nucleotide C# #1 (the NuGet package Microsoft.Collections.Extensions).
json has no other entries.
