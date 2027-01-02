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
| [`ai2.rs`](src/bin/ai2.rs), AI variant 2 | written by the same AI assistant over several rounds, each measured with callgrind and improved: a SIMD compare finds the `;` (SSE2; AVX2 where the CPU level has it), a word hash of the name (crc32c where the CPU level has it), a branch-free temperature parse, an own open-addressing table of 16,384 slots (4,096 in its first version, which looped forever past 4,096 names; the rules allow 10,000), the end of the input run from a padded copy so that nothing reads past the end; `mmap` and `unsafe` throughout, **no UTF-8 validation** |
| [`examples/1brc.nika`](../../examples/1brc.nika) | a grammar over the whole file read as `Bytes`, a `par_fold`, names that are slices of a mapped file, `std`'s `HashMap` keyed by them, each name checked as UTF-8 once, where it is printed |
| [`fast.nika`](fast.nika) | the building blocks of AI variant 2 as far as today's `std` has them: the mapped file read as `Bytes`, each row's `;` looked for in the 32 bytes from its start with `simd::Fixed[u8, 32]` (`simd::load`, `eq`, `first()`), each load proved inside the input (the line's end follows from the temperature's shape), the name's first sixteen bytes read as two words with `u64_le`, cut to the name by a mask looked up by its length and no branch, as its hash and key, the temperature from one word without a branch, an own open-addressing table in a `Vec`, the last rows read from a copy with zeros behind them; no `unsafe`, each station's name checked as UTF-8 once, where it is printed. On more than one core it cuts the file with `par_pieces` and folds the pieces with `Par::fold` |
| [`fast-unsafe.nika`](fast-unsafe.nika) | `fast.nika` with the claims a programmer who knows the 1BRC format vouches for, each in `unsafe { assume(…) }` (ADR-contracts-v1): the table's index in range, a name of at most 100 bytes inside the input, the `;` at least 16 bytes before the end, the temperature's `.` as its second, third or fourth byte, its value at most 99.9, fewer than 10 000 stations, the sums and counts below 10^15 and 10^12. Every one holds for a valid 1BRC file. Where the CPU level has `crc32` (`x86-64-v3`), it hashes the name's two words with `hash::crc32c`, chosen while it is built |
| human-written Rust and C++ ([`brc.nika`](brc.nika), [`human/`](human)) | [beowolx `fast_1brc`](https://github.com/beowolx/fast_1brc), fetched at a fixed commit (it has no licence, so nothing of it is in the repository); [sheplu `1brc`](https://github.com/sheplu/1brc)'s `v12_pairs`, fetched at a fixed commit (MIT, written for aarch64 macOS: [`human/sheplu/x86-64.patch`](human/sheplu/x86-64.patch) compiles its NEON functions on aarch64 only and its Darwin QoS call nowhere else, and changes nothing else; its later stages, `v19` on, are NEON and do not build on x86-64); and automataIA's [`v20_safe`](https://github.com/automataIA/1brc-rs) and `v16_flat_table` (MIT, in [`human/automataia`](human/automataia), `v16` derived and corrected by its patch); and in C++ [lehuyduc `1brc-simd`](https://github.com/lehuyduc/1brc-simd), fetched at a fixed commit (no licence either); all five run on every core |

Each pair is compared like for like: `naive.nika` with `naive.rs`, `1brc.nika`
with the two AI variants, `fast.nika` with AI variant 2, `fast-unsafe.nika`
with the human-written programs. They are the comparison that counts for
speed.

## Where the figures are

This file holds the method, not the figures, so that nothing in it goes
stale. The figures are in two places:

* **The [1BRC study](https://nikaia-lang.org/fast/against-tuned-rust.html)**:
  every program per row at 16 codegen units, at `x86-64` and `x86-64-v3`,
  what the results say, the techniques each program uses and what is left to
  build.
* **The [performance page](https://nikaia-lang.org/research/performance/)**:
  the same programs counted again each day on the newest tested state
  (`brc.nika -- 1000000 --tsv`, `tools/bench-history.nika`), as a chart and a
  table.

`nikaia run benches/brc/brc.nika` prints the whole table at 1 and 16 units
for whoever wants to count it on their own machine.



## How it is measured

```sh
nikaia run benches/brc/brc.nika             # the table, 1 000 000 rows
nikaia run benches/brc/brc.nika -- 200000   # quicker
nikaia run benches/brc/brc.nika -- 1000000 --tsv  # the rows of the daily history
```

* **Counts, not a clock.** Instructions and mispredicted branches per row,
  counted by callgrind (`--branch-sim=yes`) over the whole process. On a
  shared machine the same binaries swap places from one timed round to the
  next; a count does not move. The start-up and the output are in the count;
  at a million rows they are a small part of each row's. The challenge's
  billion rows are out of callgrind's reach, which runs a program many
  times slower.
* **The same answer first.** Every program's output is compared byte for byte
  with `naive`'s, at each setting, including Nikaia's on every core, before
  anything is counted. In `--tsv` a program not written for this bench
  (`ai1`, `ai2`, `human-*`) that disagrees is left out of the rows with a
  `SKIP:` line on standard error; a Nikaia program or `naive` that disagrees
  stops the run (#3470). lehuyduc's program disagrees at 200 000 rows on one
  station whose mean is exactly 5.95: the official rounding (`naive`'s, the
  Java baseline's `Math.round`) takes it up to 6.0, lehuyduc's
  `std::round((double)sum / 10.0 / cnt * 10.0)` lands just below and gives
  5.9. The 1 000 000-row input holds no such tie.
* **Release builds on both sides.** The Rust programs are `cargo build
  --release` (`opt-level = 3`, no overflow checks). Nikaia's is a project
  built with `nikaia build` at `opt-level = 3`, no debug assertions; it keeps
  the overflow checks the language promises. **Neither side uses link-time
  optimisation**, and both link glibc statically: a Nikaia program does so by
  default (ADR-static-link-v1), the Rust ones by
  `-C target-feature=+crt-static`.
* **Safe and unsafe Nikaia.** Every Nikaia program is counted as it is
  built by default (ADR-prover-checks-v2 D11): a check the compiler proved
  is left out, and a check it did not prove stays. **Safe** is a program
  with no `unsafe` in its own source (`naive.nika`, `1brc.nika`,
  `fast.nika`); **unsafe** is one that states claims in
  `unsafe { assume(…) }` (`fast-unsafe.nika`), which the compiler believes.
  What stands behind a left-out check is the prover, or for an `assume` the
  programmer. The memory `main` holds at its end is left to the operating
  system (`skip-free-at-exit:on`, ADR-348) in every Nikaia build.
* **Two codegen-unit settings, the same on both sides each time: 1 and 16**
  (release's default). Which unit rustc puts a function in decides whether
  LLVM inlines it into the hot loop, on both sides, so one setting alone
  could pick the winner. `brc.nika` sets the count per run:
  `CARGO_PROFILE_RELEASE_CODEGEN_UNITS` for the Rust programs, each setting
  in a target directory of its own, and `CARGO_PROFILE_DEV_CODEGEN_UNITS`
  for the Nikaia project (a project cannot say it yet, #692). Each Rust
  program is a binary of its own, for the same reason.
* **One core for the programs written for this bench.** AI variant 2 runs
  on one, so the Nikaia programs are counted at `user-pool = 1` in their
  runtime configuration (ADR-threads-v3 D2), where `task::cores()` is 1.
  `1brc.nika` and `fast.nika` at the default pool, on every core, are
  checked for their output and not counted: under callgrind the number of
  pieces, each a table to fill and merge, depends on how the threads were
  scheduled.
* **The CPU level** is `x86-64` (SSE2), the default on both sides. The
  `x86-64-v3` builds (AVX2, BMI2, SSE 4.2) are AI variant 2 with
  `-C target-cpu=x86-64-v3` in `RUSTFLAGS` and the Nikaia programs with
  `nikaia build --cpu=x86-64-v3`, at the same unit counts.
* **The human-written programs** are built by `human/build.sh` at the
  bench's settings (`opt-level = 3`, no LTO, `panic = "unwind"`, 1 and 16
  units, `x86-64` and `x86-64-v3`, glibc linked statically), overriding their projects' profiles, and
  once as their authors build them. lehuyduc's C++ is built with its
  authors' `g++ -O3 -std=c++17` at `x86-64-v3` (it is AVX2 throughout and
  does not compile for `x86-64`), its thread count compiled in; a single
  translation unit has no codegen units, so its one count stands at both
  settings, and its counts include the process it forks. They run on every
  core; callgrind runs the threads one at a time and counts them all, so a
  count is the total work. sheplu's thread count is set to the core count,
  its own default being 8. The authors' own build is `target-cpu=native`,
  which callgrind cannot run where `native` has AVX-512; their profile at
  `x86-64-v3`, linked statically like the rest, is counted instead.
* **Length in tokens**, by [`scripts/tokens.nika`](../../scripts/tokens.nika),
  the same rule for both languages: identifiers, keywords, numbers, literals
  and operators count, comments and whitespace do not, `use` lines do. Each
  file is counted whole.
* **The input** is `gen`'s: 413 stations, the count the real file has, about
  a quarter of the names non-ASCII, from a fixed seed. The rules allow up to
  10 000 stations, and 1BRC had a separate evaluation with 10 000 keys, so
  `brc.nika` counts the bench's own programs (the Rust ones and the Nikaia
  ones) a second time, on an input of 10 000 stations
  (`gen <rows> <file> 10000`), in a second table; the human-written
  programs are counted on 413 only. The first 413 names of that file are the
  413 of the default one.

## The maps' size hint

`naive.rs`, `naive.nika`, `ai1.rs` and `examples/1brc.nika` build `std`'s
map (`hashbrown`'s table on both sides) with a size hint of 413, the
stations of the real file: `HashMap::with_capacity(413)`,
`HashMap(capacity: 413)`. Without one, a map grows about 9 times on the way
to 413 stations. The hint is a minimum: on 10 000 stations the maps still
grow. A hint of 10 000 would make the table about 24 times larger than the
real file needs, and every lookup would touch the larger table. Each pair
has the same hint: `naive.rs` and `naive.nika`; `ai1.rs` and
`examples/1brc.nika`, which gives each piece's map the hint. `ai2.rs`,
`fast.nika` and `fast-unsafe.nika` have tables of their own, 16 384 slots.

A hint stays where it is not worse on the 413-station input. Each program
was counted with and without the hint by callgrind (`--cache-sim=yes
--branch-sim=yes`), on 1 000 000 rows, at 16 codegen units and `x86-64`,
on one core (2026-12-13, Nikaia at 06c2f960e, every program still linked
dynamically). The table gives the whole
run's counts, without the hint, then with it. "D1 misses" are first-level
data misses, reads and writes. "LL misses" are last-level misses,
instructions and data. "Mispredicted" counts conditional and indirect
branches:

| program | stations | instructions | with hint | D1 misses | with hint | LL misses | with hint | mispredicted | with hint |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `naive.rs` | 413 | 859,683,199 | 858,958,826 | 579,080 | 577,897 | 255,644 | 255,619 | 8,674,007 | 8,656,867 |
| `naive.nika` | 413 | 365,340,450 | 365,302,497 | 568,502 | 565,196 | 257,277 | 257,208 | 7,496,437 | 7,913,233 |
| `ai1.rs` | 413 | 312,380,626 | 312,291,735 | 381,195 | 381,471 | 255,661 | 255,596 | 3,615,050 | 3,611,663 |
| `examples/1brc.nika` | 413 | 156,025,390 | 155,453,074 | 344,059 | 337,446 | 261,276 | 260,969 | 1,026,074 | 1,018,926 |
| `naive.rs` | 10 000 | 941,459,243 | 941,269,615 | 3,662,808 | 3,655,879 | 307,067 | 307,016 | 9,402,703 | 9,412,162 |
| `naive.nika` | 10 000 | 427,395,283 | 427,358,591 | 3,624,625 | 3,625,160 | 312,516 | 312,518 | 7,758,695 | 8,592,993 |
| `ai1.rs` | 10 000 | 378,071,721 | 378,594,588 | 3,414,780 | 3,414,391 | 311,019 | 311,000 | 4,362,732 | 4,320,006 |
| `examples/1brc.nika` | 10 000 | 238,296,454 | 237,673,676 | 4,318,678 | 4,310,356 | 374,506 | 374,211 | 2,134,261 | 2,120,613 |

On 413 stations the hint saves instructions and last-level misses in all
four programs, and first-level misses in three. `ai1.rs` has 276 more D1
misses (0.07 %) and 88,891 fewer instructions. `examples/1brc.nika` saves
the most, 0.37 % of its instructions, since it is the cheapest of the four
per row. So every hint stays.

`naive.nika` mispredicts 416,796 more branches with the hint. They come
from `memchr_aligned` in Rust's `core` (`lines` finding each line's end,
2,429,363 without the hint, 2,649,402 with it), which never touches the
map. Callgrind's branch simulator keys its predictor by code address, so a
change to the code's layout moves its count; nothing in the program
branches differently. The table's mispredictions of `naive.nika` carry
this.

## The checks left on a row of `examples/1brc.nika`

Each check the row of `examples/1brc.nika` still pays, read from the hot
function's machine code (`objdump -d -l`) and callgrind's per-instruction
counts, `--dump-instr=yes` (#3550):

* `short_mix` and `hash_long` in `runtime/hash.nika`, `len as u64`: LLVM
  removes the check, so the binary holds none.
* `self.sum += temp as i64`: needed, since the sum has no bound. It costs an
  add and a `jo`.
* The `.take()` after `scan_to_bytes` that winnow-grammar emits: until
  winnow-grammar 9562bd0 it was winnow's checked `split_at`. Its end is a
  find hit or the input's length, so since da60154 it takes without the
  check (`take_in_bounds`).
* One checked `split_at` is left in the function. It comes from the `dec`
  read of the temperature, on its path for a run of digits the branch-free
  read does not take, and it never runs on these inputs.

None of these is left for Nikaia's prover. Counted on 1,000,000 rows of
`measurements-1000000.txt` with `benches/map/measure.nika`'s manifest (one
codegen unit), `user-pool = 1`, `io-method = "blocking"`, built with
`RUSTFLAGS='-C debuginfo=1 -C strip=none'` (2026-12-20, develop 77abe7f4e,
the old pin by rewriting the program's manifest). Both outputs are equal.
The difference also holds da60154's branch-free `dec` read (#3548), not
only the dropped check.

| winnow-grammar | Ir | Ir a row | mispredicted | split_at checks run a row |
|---|---:|---:|---:|---:|
| 9562bd0 | 151,533,935 | 151.5 | 1,021,502 | 1 |
| da60154 | 142,001,688 | 142.0 | 781,653 | 0 |

## Why `fast-unsafe.nika` exists

It is not there to show that Nikaia is cleverer than the people who wrote
the fastest Rust programs; it uses their tricks. It is there to show that
the language reaches as far: that every optimisation close to the hardware a
tuned Rust program makes (a search a block at a time, a name read as words,
a branch-free parse, an instruction chosen by the CPU level, claims about
the input the compiler may believe) can be written in Nikaia, and where a
claim is needed, with one `assume` the reader sees, not with `unsafe` spread
through the program. `fast.nika` beside it shows how much of that the prover
already makes safe; the gap between the two is what the prover still has to
learn.

## Why two AI variants

AI variant 1 shows the state after one request: an AI assistant asked once
for an optimised solution. AI variant 2 is the same assistant after several
rounds of research and improvement, each round measured with callgrind. The
gap between them shows that an AI-written program is not optimal from one
prompt: it needs iterations, review and measurement, as Nikaia itself is
built in many rounds. That is why Nikaia leaves to its compiler what would
otherwise cost rounds of prompting and fixing. Whether stronger models
change this is left open.

## What this does not claim

Nothing about the 1BRC leaderboard. The entries there are SWAR over raw
bytes, hash tables sized to the key count with the keys stored inline, no
UTF-8 anywhere, and every core. AI variant 1 is a single-threaded, readable
version of that idea and stops short of it; AI variant 2 goes most of the
way, still on one core, and `fast.nika` takes its building blocks as far as
`std` has them, counted on one core too. The questions this bench answers
are whether a grammar that describes the file costs you the loop a
specialist writes, and what that loop costs when it is written in Nikaia.
Nothing here is a time: the counts say how much work each program does, not
how fast it runs on a given machine.

## The files

* `src/bin/naive.rs`, `src/bin/ai1.rs`, `src/bin/ai2.rs`: the three Rust
  programs, each a binary of its own.
* `naive.nika`: the naive Nikaia program; `examples/1brc.nika` is the
  grammar program.
* `fast.nika`: the safe Nikaia program written for speed, against `ai2.rs`.
* `fast-unsafe.nika`: `fast.nika` with the format's claims as `assume`s,
  against the human-written programs.
* `human/`: the scripts that fetch and build the human-written programs, and the patches they apply.
* `src/bin/gen.rs`: the input, `gen <rows> <file> [<stations>]`, 413
  stations by default, at most 10 000.
* `brc.nika`: builds everything, checks the outputs agree, counts, prints
  the table, or with `--tsv` the rows of the daily history
  (`tools/bench-history.nika`).
