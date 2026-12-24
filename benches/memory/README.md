# Memory benchmarks

Nine programs, each for one pattern of memory use, written as idiomatic
Nikaia (`main.nika`, no hand tricks) and as tuned Rust (`rust.rs`). Six of
them, from the Perceus and Lean 4 benchmark suites, also have a Koka
(`koka.kk`) and a Lean 4 (`lean.lean`) version. All versions of a program print
byte-identical output.

## Results

Instructions (Ir) counted with callgrind; allocations as defined below; peak
resident memory in KB. Lower is better.

| Program (argument) | Pattern | Nikaia Ir / allocs / peak | Rust | Koka | Lean |
|---|---|---|---|---|---|
| binarytrees (16) | short-lived trees, one long-lived | 683,379,973 / 14,898,553 / 12,772 | 3,779,647,468 / 14,898,530 / 12,796 | 1,104,795,817 / – / 11,304 | 669,002,812 / – / 12,780 |
| cfold (20) | tree rewritten by value | 495,308,047 / 25,165,829 / 640,592 | 858,015,667 / 2,621,442 / 182,392 | 547,976,534 / – / 158,356 | 851,258,364 / – / 139,200 |
| deriv (10) | tree rebuilt, parts shared | 19,034,907,246 / 150,488,997 / 1,891,460 | 15,106,540,567 / 36,632,261 / 997,600 | 7,394,679,031 / – / 465,828 | 10,409,677,251 / – / 441,608 |
| nqueens (13) | lists shared between branches | 9,630,241,797 / 48,978,900 / 209,056 | 4,837,873,115 / 4,675,089 / 161,348 | 4,612,099,349 / – / 97,876 | – ¹ |
| rbtree (200000) | persistent tree updated in place | 974,808,375 / 13,595,929 / 14,176 | 271,211,105 / 200,006 / 12,804 | 268,093,358 / – / 11,220 | – ¹ |
| rbtree-ck (4000) | old versions kept (sharing) | 333,380,176 / 3,380,354 / 101,688 | 26,541,545 / 91,383 / 12,800 | 6,908,891 / – / 11,276 | – ¹ |
| wordfreq (1000000) | many small strings, hash map | 714,356,364 / 1,000,024 / 12,820 | 580,445,847 / 50,022 / 12,800 | | |
| buffers (2000) | large lists that grow and are dropped | 2,806,333,751 / 53,066 + 34,047 reallocs / 12,828 | 2,354,780,958 / 23 + 33 reallocs / 12,788 | | |
| tasks (1000000) | values made in parallel tasks, sent back | 815,907,600 / ² / 12,976 | 866,948,302 / 1,001,265 / 27,812 | | |

**allocs**: Nikaia: `mem::allocations()` of the main thread at exit (its
small-block allocator, `crates/unsafe/task-block`, is inlined, so callgrind
does not see its calls); Rust: the calls of `__rust_alloc`,
`__rust_alloc_zeroed` and `__rust_realloc` that callgrind counts. Koka
(mimalloc) and Lean inline their allocators: not countable (–).

¹ The Lean ports of nqueens, rbtree and rbtree-ck were not verified to update
in place: rbtree costs about 137,000 instructions per insert, which looks like
a copy of the tree at each insert. Their figures are left out until a port is
shown to keep its values unique.

² tasks allocates in the worker threads, which `mem::allocations()` of the main
thread does not count (1,074). callgrind counts 1,001,134 `__rust_alloc` and
999,966 `__rust_realloc` calls in the workers: one allocation per label, as in
Rust, and one growth per label (see below).

## Where Nikaia stands

* **Ahead**: binarytrees (5.5 times fewer instructions than Rust's `Box`
  trees, as fast as Lean, ahead of Koka), cfold in instructions, tasks in
  instructions and peak, wordfreq against the
  idiomatic Rust (`format!` and `entry`: 1,048,410,686 Ir, 1,999,827 allocs);
  the tuned Rust above reuses one buffer for the key.
* **Behind, by design**: nqueens, rbtree-ck and part of deriv keep old values
  while building new ones. Nikaia never copies behind the program's back: a
  value used again after it was given away is refused (`NK2105`) until the
  program writes the copy with `.clone()` (ADR-005 §3, ADR-037 D3,
  ADR-tether-v1 D3), and then it pays for that copy. Sharing instead is
  written with `Shared[T]` / `SharedMut[T]` (ADR-312 D1/D2); the idiomatic
  programs write the clones, so they pay the copies.
* **Behind, defects** (each with a probe):
  * A boxed child put back unchanged into the rebuilt node keeps its box
    (#4763): rbtree, cfold, deriv.
  * A variant without values in a boxed field costs an allocation (a tree
    allocates for every leaf) (#4768): rbtree, cfold, deriv.
  * A function that takes its tree by value (rbtree, cfold, deriv) still makes
    a new box for each node it rebuilds. One that only reads its tree reuses
    the boxes at the tree's last use (#577).
  * A list that grows past a page in a task block is copied whole at every
    growth (#4771): buffers, 24 % of its instructions in `memcpy`.
  * An f-string's text is not sized ahead, so every f-string with a hole grows
    once (a realloc per label) (#4772): tasks, wordfreq, buffers.
* **Not explained yet**: cfold's peak (640 MB against Rust's 182 MB) with
  fewer instructions. Suspected: the task block keeps the pages of freed small
  blocks, or the churn of same-sized nodes fragments them; not traced.

## Method

As `docs/measuring.md`: callgrind, never time; each program its own binary;
the same release settings on both sides: opt-level 3, one codegen unit,
`x86-64-v3`, LTO off, overflow checks off.

* Nikaia: a package with `main.nika` as `src/main.nika`, `nikaia.toml` with
  `[build.x86_64-linux] opt-level = 3, codegen-units = 1`, and
  `runtime.toml` with `io-method = "blocking"` (callgrind, #1874);
  `RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3`. For the
  allocs column the same program with `use std::mem` and
  `eprintln(f"{mem::allocations()}")` after its work.
* Rust: `RUSTFLAGS='-C target-cpu=x86-64-v3 -C overflow-checks=off' cargo
  build --release` in this directory (`Cargo.toml`, a workspace of its own).
* Koka 3.1.2: `koka -O2 -o prog koka.kk` (gcc, mimalloc).
* Lean 4.15.0: `lean -c prog.c lean.lean`, then `leanc -O3 -march=x86-64-v3`.
* Counting: `valgrind --tool=callgrind ./prog ARG`; cfold and deriv need
  `ulimit -s unlimited` (deep recursion in every language). Peak: the
  `ru_maxrss` of the program run alone, without valgrind.
