# Decision basis: how programs get, reuse and free memory (#2383)

A study for the owner's decision: options with measured figures and a
recommendation. Nothing here is decided and no allocator is changed; the
steps are filed once the owner has chosen. Figures are **measured** (with the
command), an **estimate** says how it was reached.

## 1. Method

Counted with callgrind (valgrind 3.22, instructions), allocation profiles
with DHAT, on commit e9d6d76e0 (the driver's binary `target/bins/e9d6d76e0d02/nikaia`,
the `fast` profile, 2026-12-05). Another allocator is swapped in under the same
binary with `LD_PRELOAD`: Rust's `System` calls `malloc`, so the binary,
its `Counting` wrapper (ADR-testing-v1 D11) and the output stay the same; every row
below printed the same bytes as its glibc row. jemalloc is Ubuntu's
`libjemalloc.so.2`; mimalloc 2.1.7 is the C source of the
`libmimalloc-sys-0.1.39` crate, `gcc -O3 -shared -DMI_MALLOC_OVERRIDE src/static.c`.

Workloads: two compile rows of `benches/perf.baseline`, `check --bounds
scripts/gate.nika` and `check --bounds benches/game/game.nika`, the large
row `check --bounds scripts/drive.nika`, and one program,
`benches/game/binary-trees/main.nika` at depth 14, built as the perf gate
builds it (`opt-level = 3`, one codegen unit) and run with `io-method =
"blocking"`.

## 2. Where the compiler's instructions go (measured)

| workload | instructions | glibc `malloc.c`, self | `__rust_alloc` shims + `Counting` | together |
| :--- | ---: | ---: | ---: | ---: |
| gate | 1,217,424,842 | 366,643,711 (30.1 %) | 67,188,563 (5.5 %) | 35.6 % |
| game | 729,812,655 | 217,046,813 (29.7 %) | 40,161,499 (5.5 %) | 35.2 % |
| drive | 34,791,115,695 | 10,826,015,814 (31.1 %) | 1,859,687,176 (5.3 %) | 36.4 % |

The issue's "about 31 %" holds: glibc's own code is 30 %, the shims and
the count around each call another 5.5 %. On gate, glibc takes
1,651,285 `malloc`, 1,643,392 `free` and 121,682 `realloc` calls: about
107 instructions a call, a `malloc`-`free` pair with its shims about 250.
414,837 of the mallocs (25 %) miss the thread cache and go to `_int_malloc`.
`malloc_consolidate` runs 7,595 times at about 2,050 instructions each
(15.6 M, 1.3 %; on drive 161,769 times, 416.6 M, 1.2 %): on gate 6,346
calls come from requests of 1 KiB and more (glibc sweeps its fast bins
before such a request), 1,249 from frees that merge to 64 KiB and more. Fragmentation is not the cause: it is glibc sweeping the
small chunks the thread cache (7 per size) could not hold.

## 3. What the compiler allocates (measured, DHAT, gate)

1,774,362 blocks, 161 MB in all; at the peak 16.8 MB in 89,694 blocks;
2.6 MB in 9,294 blocks still held at the end.

| mean size of the site | blocks | | mean lifetime of the site (instructions) | blocks | bytes |
| :--- | ---: | --- | :--- | ---: | ---: |
| ≤ 16 B | 56.6 % | | ≤ 1,000 | 29.1 % | 13.8 % |
| ≤ 32 B | 13.9 % | | ≤ 10,000 | 29.6 % | 25.1 % |
| ≤ 64 B | 9.1 % | | ≤ 100,000 | 19.0 % | 24.7 % |
| ≤ 128 B | 6.9 % | | ≤ 1 M | 10.1 % | 12.7 % |
| ≤ 512 B | 11.1 % | | ≤ 100 M | 6.0 % | 11.0 % |
| larger | 2.3 % | | longer | 6.2 % | 12.7 % |

So most blocks are tiny and die within a few thousand instructions. The
largest sites (first frame of our own code): `check_visit_children` 87,811
blocks of 33 B living 1,142 instructions, `check_visit_preorder` 69,258 of
39 B (761), `visited_in_expr` 55,412 of 44 B (796), `property_base` 30,060
of 6 B (634), `CheckState::binding` 27,190 of 16 B (1,004): a list of
children or a small text built per node and dropped at once. The prover's
sites (`prover_expr_stmt`, `untracked_in`, `prover_outside_block`) are
larger and live 0.1-1 M instructions, inside one function's proof. A
second cost on the same path is copying, not allocating: `BTreeMap::clone`
of `Set[String]` and `Map[String, FnContract]` subtrees is 5.6 % of gate
inclusive, 6.0 % of game; it belongs to the issue on the compiler
allocating less.

## 4. Options

### A. A size-class allocator in place of glibc (measured)

| workload | glibc | jemalloc | mimalloc | glibc, `tcache_count=1000` |
| :--- | ---: | ---: | ---: | ---: |
| gate | 1,217.4 M | 1,046.7 M (−14.0 %) | 970.5 M (−20.3 %) | 1,118.1 M (−8.2 %) |
| game | 729.8 M | 628.8 M (−13.8 %) | 584.2 M (−20.0 %) | 668.6 M (−8.4 %) |
| drive | 34,791.1 M | 29,084.5 M (−16.4 %) | 27,178.3 M (−21.9 %) | not counted |

The allocator's own code on gate: glibc 366.6 M, jemalloc 196.6 M,
mimalloc 97.8 M (about 29 instructions a call against 107); on drive
10,826 M, 5,272 M and 2,603 M (95.7 M calls: 113 against 27 a call). Peak memory
(`ru_maxrss`, native): drive 162.9 MB glibc, 162.5 MB jemalloc, 157.6 MB
mimalloc; gate 52.8 / 55.5 / 54.0 MB. `glibc.malloc.mxfast=0` (no fast bins,
so no consolidation) is worse, +5.1 % on gate. `tcache_max=4096` adds nothing
over `tcache_count=1000`. A tunable is read from the environment at start,
so a program cannot set it for itself; it is no option for programs.

Cost of the choice: mimalloc is C (about 10 k lines) built by `cc` in the
`libmimalloc-sys` crate, a new dependency of `nikaia-std`, and a platform
primitive (ADR-platform-layer-v1). It changes no line of Nikaia and keeps
`Counting` in front. It also is what #1493 (choosing the allocator) would
name as the default outside a task's block.

### B. Arenas: a region freed whole (measured on binary-trees)

binary-trees, depth 14, all the same output:

| entry | instructions |
| :--- | ---: |
| Rust, `Box` per node, glibc | 812,549,152 |
| Rust, `Box` per node, jemalloc | 630,307,325 |
| Rust, `Box` per node, mimalloc | 432,135,390 |
| Nikaia today: each box in the task's block (ADR-327 D12, D16, D17) | 446,768,894 |
| Rust, a bump arena per tree, reset after it (scratch control) | 208,483,915 |
| Rust entry `rust-5.rs`, bumpalo per tree (`benches/perf.baseline`, 2026-12-21 at f17fee56; the 275,393,182 first quoted here counted every run twice, #2904) | 141,858,267 |

The Nikaia row did not record its build setting. The run of "The program
allocator takes small blocks from size classes of its own" (#3298) counts
564,946,428 for the same program with opt 3, one unit and overflow checks
on (`RUSTFLAGS='-C overflow-checks=on'`, the checks the prover could not
remove; those it proved are gone in every build, ADR-prover-checks-v2
D11). Which setting gave the 446.8 M row is not known. Name the setting
with each figure and compare an arena against the same one.

The task's block already beats glibc by 45 % and matches mimalloc; its
`Boxed::at` costs 48 instructions a box, the drop with `give_chained` 55
(3,200,348 boxes). An arena per tree would take about half the program off
again (−53 %): an allocation is a pointer bump, and nothing is freed one by
one. ADR-327 D12 already names the form, "nested bump regions over `pages`
(a task, a loop turn, with a spill to `pages`), measured first (#1457)": this
is that measurement for a loop turn. In the compiler a region per phase or
per function proof fits the prover's sites (they die with the proof), but
the compiler's lowered code still allocates `Vec` and `String` from the
global allocator: it reaches no block until the emitter places lists and
text (#490 step 5).

### C. Reuse: a list cleared and kept (estimate)

58.7 % of gate's blocks (1.04 M) live under 10,000 instructions, most of
them the visitors' child lists above. Kept and cleared instead of dropped
and allocated again, they cost nothing per node: at most 1.04 M × 250 ≈
260 M instructions, 21 % of gate under glibc, about 1.04 M × 70 ≈ 70 M (7 %)
under mimalloc (**estimate**, an upper bound from the DHAT counts and the
per-call costs above; no site was changed). The language already knows the
last use: Perceus-style reuse is built for stream buffers (a buffer freed in
a loop is the next read's buffer, ADR-stream-buffers-v1 D5); the same for a
`List` dropped and built again in the same function or loop turn is a
lowering, no new syntax. The visitor case is also a plain code change
(a walk with a callback, or one scratch list), which is the
allocating-less issue's.

### D. Deferred frees (measured in part)

What a deferred free would save on gate is the consolidation, 15.6 M
(1.3 %), and mimalloc already removes it (it has no fast bins). Freeing at
the end of a phase is the arena of B; on its own it moves the same frees
later and saves nothing. Not measured: the teardown at the compiler's exit
(6.2 % of the blocks live past 100 M instructions, freed at the end).

## 5. Recommendation

1. **A (mimalloc behind `Counting`)** first: −20 % of every compile, the same
   output, no change to any Nikaia program, about the same peak memory. For
   programs it is the allocator outside the task's block, which #1493 decides;
   the step is a platform primitive (ADR-platform-layer-v1) and a new C
   dependency, which is why it is the owner's.
2. **B as #1457's build**, for programs: a region per loop turn (or per
   value whose every use ends in the turn, as ADR-327 D17 already follows
   returns), with binary-trees as the measure (446.8 M today, 208.5 M for the
   control). For the compiler, after #490 step 5.
3. **C as a lowering** (reuse of a dropped list's buffer for the next list
   of the same type in the same turn), measured on the visitor sites of
   section 3; the visitors themselves go to the allocating-less issue now.
4. **D not on its own**: A removes its measured part.
