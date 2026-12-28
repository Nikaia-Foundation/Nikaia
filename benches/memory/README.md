# Memory benchmarks

Nine programs, each for one pattern of memory use, written as idiomatic
Nikaia (`main.nika`, no hand tricks) and as tuned Rust (`rust.rs`). Six of
them, from the Perceus and Lean 4 benchmark suites, also have a Koka
(`koka.kk`) and a Lean 4 (`lean.lean`) version. All versions of a program print
byte-identical output.

## Results

Instructions (Ir) counted with callgrind; allocations as defined below; peak
resident memory in KB. Lower is better. *Commit* is the one whose compiler and
programs the Nikaia and Rust figures were measured on. Koka and Lean were not
measured again: their figures are of 2026-12-23.

| Program (argument) | Pattern | Commit | Nikaia Ir / allocs / peak | Rust | Koka (2026-12-23) | Lean (2026-12-23) |
|---|---|---|---|---|---|---|
| binarytrees (16) | short-lived trees, one long-lived | c0f153f7d4 | 605,975,138 / 7,361,920 / 3,536 | 3,779,650,949 / 14,898,530 / 10,472 | 1,104,795,817 / – / 11,304 ³ | 669,002,812 / – / 12,780 ³ |
| cfold (20) | tree rewritten by value | c0f153f7d4 | 1,065,563,971 / 4,194,320 / 345,776 | 1,615,582,778 / 3,145,731 / 182,312 | 547,976,534 ⁴ / – / 158,356 | 851,258,364 ⁴ / – / 139,200 |
| deriv (10) | tree rebuilt, parts shared | c0f153f7d4 | 20,195,577,860 / 150,489,008 / 1,891,512 | 15,106,544,235 / 36,632,261 / 997,472 | 7,394,679,031 / – / 465,828 | 10,409,677,251 / – / 441,608 |
| nqueens (13) | lists shared between branches | c0f153f7d4 | 10,549,331,223 / 44,304,008 / 191,152 | 4,837,318,238 / 4,675,089 / 161,236 | 4,612,099,349 / – / 97,876 | – ¹ |
| rbtree (200000) | persistent tree updated in place | c0f153f7d4 | 714,758,222 / 3,160,128 / 7,604 | 271,214,625 / 200,006 / 11,500 | 268,093,358 / – / 11,220 ³ | – ¹ |
| rbtree-ck (4000) | old versions kept (sharing) | c0f153f7d4 | 237,839,055 / 1,639,497 / 51,716 | 26,544,984 / 91,383 / 3,124 | 6,908,891 / – / 11,276 ³ | – ¹ |
| wordfreq (1000000) | many small strings, hash map | c0f153f7d4 | 699,306,543 / 1,000,024 / 5,024 | 578,607,431 / 50,022 / 6,064 | | |
| buffers (2000) | large lists that grow and are dropped | c0f153f7d4 | 2,937,826,656 / 53,066 / 2,624 | 2,354,784,314 / 23 / 2,748 | | |
| tasks (1000000) | values made in parallel tasks, sent back | c0f153f7d4; Nikaia 0944923223 ² | 815,907,600 / ² / 12,976 ³ | 873,514,313 / 1,001,265 / 22,320 | | |

**allocs**: Nikaia: `mem::allocations()` of the main thread at exit (its
small-block allocator, `crates/unsafe/task-block`, is inlined, so callgrind
does not see its calls); Rust: the calls of `__rust_alloc`,
`__rust_alloc_zeroed` and `__rust_realloc` that callgrind counts. Koka
(mimalloc) and Lean inline their allocators: not countable (–).

¹ The Lean ports of nqueens, rbtree and rbtree-ck were not verified to update
in place: rbtree costs about 137,000 instructions per insert, which looks like
a copy of the tree at each insert. Their figures are left out until a port is
shown to keep its values unique.

² tasks does not build on c0f153f7d4: the compiler refuses its `par_iter` with
an internal error (#6055). The Nikaia figures are of 2026-12-23, by the
compiler of 0944923223 with the same program. tasks allocates in the worker threads,
which `mem::allocations()` of the main thread does not count (1,074). callgrind
counted 1,001,134 `__rust_alloc` and 999,966 `__rust_realloc` calls in the
workers: one allocation per label, as in Rust, and one growth per label (see
below).

³ Probably too high. Linux carries the peak of the process that starts a program
over into its `ru_maxrss`, and nearly every small program measured that day read
between 11 and 13 MB, whatever it did. See *Method*.

⁴ Doubtful. Rust's cfold figure of the same day was the count up to a stack
overflow: valgrind limits the main thread's stack to 16 MB unless told
otherwise. Whether Koka and Lean ran to the end was not recorded.

## Where Nikaia stands

Nikaia needs fewer instructions than the Rust version in binarytrees (6.2 times
fewer than `Box` trees), cfold (1.5 times fewer) and, in the count of
2026-12-23, tasks. Its peak is lower in binarytrees, rbtree, wordfreq and
buffers.

### Behind because the program writes a copy

nqueens, rbtree-ck and most of deriv keep old values while they build new ones.
Nikaia does not copy such a value on its own: using it again after it was given
away is refused (`NK2105`) until the program writes `.clone()` (ADR-005 §3,
ADR-037 D3, ADR-tether-v1 D3), and the program then pays for the copy. Sharing
is written with `Shared[T]` / `SharedMut[T]` (ADR-312 D1/D2). The Rust versions
share their nodes, the idiomatic Nikaia programs clone them. Clones make up
34,954,236 of nqueens' allocations, 1,598,000 of rbtree-ck's and 105,409,468 of
deriv's.

Rust pays more for the same copies. With `Box` and `.clone()` where the Nikaia
program has them, Rust needs 16,394,769,052 Ir and 421,736 KB for nqueens, and
604,894,677 Ir and 77,360 KB for rbtree-ck.

wordfreq makes a new string for each word, because a map's `entry` keeps the
key it is given (ADR-collections-v4 D1). The Rust version writes each word into
one buffer and copies it only when it is new. Rust written the way the Nikaia
program is, with `format!` and `entry`, needed 1,048,410,686 Ir and 1,999,827
allocations on 2026-12-23.

### Behind because of an open issue

* rbtree, cfold's allocations and the rest of deriv: a rebuilt tree reuses its
  boxes only inside one function. A child handed to another function that
  builds the node is taken out of its box, and that function makes a new one
  (#6053). rbtree makes 3,160,086 boxes this way for 200,000 inserts.
* cfold's peak: the recursion is about a million calls deep, and each call
  takes 288 bytes of stack against 112 in the Rust version (#6054).
* buffers: a list that grows past a page in a task block is copied whole at
  every growth (#4771). `memcpy` takes 673,190,208 Ir, more than the whole
  distance to Rust.
* tasks: the text of an f-string is not sized ahead, so each label grows once
  (#4772). It is ahead of Rust in instructions all the same.

## Method

As `docs/measuring.md`: callgrind, never time; each program its own binary;
the same release settings on both sides: opt-level 3, one codegen unit,
`x86-64-v3`, LTO off, overflow checks off.

* Nikaia: a package with `main.nika` as `src/main.nika`, `nikaia.toml` with
  `[build.x86_64-linux] opt-level = 3, codegen-units = 1`;
  `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3`. The
  counts above were taken with `io-method = "blocking"`, which a program that
  waits for input needs under callgrind (`docs/measuring.md`). None of these
  reads any; rbtree, wordfreq and buffers also ran to the end without it. For
  the allocs column the same program with `use std::mem` and
  `eprintln(f"{mem::allocations()}")` after its work.
* Rust: `RUSTFLAGS='-C target-cpu=x86-64-v3 -C overflow-checks=off' cargo
  build --release` in this directory (`Cargo.toml`, a workspace of its own).
* Koka 3.1.2: `koka -O2 -o prog koka.kk` (gcc, mimalloc).
* Lean 4.15.0: `lean -c prog.c lean.lean`, then `leanc -O3 -march=x86-64-v3`.
* Counting: `valgrind --tool=callgrind --main-stacksize=2000000000 ./prog ARG`
  after `ulimit -s unlimited`. cfold and deriv recurse deeply, and without the
  option valgrind stops the Rust cfold at 16 MB of stack; check that the run ended with
  code 0 and printed its result.
* Peak: the `ru_maxrss` of the program run alone, without valgrind, started by
  a small C program (`fork`, `execv`, `wait4`). `/bin/true` reads 1,576 KB that
  way and about 13 MB when started from Python.
