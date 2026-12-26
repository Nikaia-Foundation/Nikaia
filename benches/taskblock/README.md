# What a memory block per task costs

[ADR-327](../../docs/specification/adr/adr-327.md) D4-D10 has a program allocate
from a block per task, with a full block ending the task, and memory a task
frees can be allocated again (D10). This counts what that costs against the
system allocator, on many short tasks that each read a request and write a
response, as a server's do, and on one long task that does the same in a loop
(a connection loop, `main`) and frees each request's memory before the next
(#490, step 1).

Seven binaries, one file each, the same workload (`src/workload.rs`); each
differs from the others only in its `#[global_allocator]`:

| binary | allocator |
|---|---|
| `global` | the system allocator (`malloc`) |
| `budget` | the system allocator, with every task's bytes counted against a budget of 64 KiB (D5's check without a block) |
| `block` | a block of 64 KiB per task: an allocation moves a pointer, nothing is given back one by one, the block is empty again when the task ends; a full block ends the task |
| `reuse` | the block cut into size classes (powers of two) with a free list each inside the block (`src/classes.rs`): a free list first, then the untouched rest, then a larger free piece split |
| `bumpreuse` | the same classes, the untouched rest first and the free lists only once the block is full |
| `pages` | the block as 16 pages of 4 KiB (`src/pages.rs`): a pointer moves through the current page and the page counts what it holds; a page whose count drops to nothing starts over (the current one) or is free again; more than a page takes a run of free pages |
| `regions` | option F (#1457): a bump region per loop turn, emptied whole at the turn's end, over `pages` for what outlives the turn; a full region takes a chunk of 16 pages (the spill). Measured in *Option F* below |

`block` cannot run the long task: it never reuses freed memory, so its block
is full within 100 requests.

```sh
benches/taskblock/taskblock.sh          # 100 000 tasks
benches/taskblock/taskblock.sh 20000    # quicker
```

The script builds with `--release` (`opt-level = 3`, no LTO), checks that all
binaries print the same bytes in both workloads, counts each with callgrind
(`--branch-sim=yes`), and subtracts a run of no task, so what is left is
the tasks' own.

## The tables

100 000 requests; a request makes 22 allocations and 7 reallocations.
Percentages against `global`.

Many short tasks:

| allocator | instructions / task | mispredicted / task |
|---|---:|---:|
| `global` | 17410 | 167.9 |
| `budget` | 17809 (+2.3%) | 174.7 |
| `block` | 10188 (-41.5%) | 88.8 (-47%) |
| `reuse` | 11179 (-35.8%) | 79.0 (-53%) |
| `bumpreuse` | 11056 (-36.5%) | 79.1 (-53%) |
| `pages` | 10713 (-38.5%) | 82.6 (-51%) |

One long task:

| allocator | instructions / request | mispredicted / request |
|---|---:|---:|
| `global` | 17438 | 175.7 |
| `budget` | 17835 (+2.3%) | 182.0 |
| `reuse` | 10978 (-37.0%) | 91.0 (-48%) |
| `bumpreuse` | 11438 (-34.4%) | 85.7 (-51%) |
| `pages` | 10696 (-38.7%) | 80.6 (-54%) |

- **A block is cheaper than `malloc`, not dearer**: 41% fewer instructions and
  half the mispredicted branches. What it saves is `malloc`'s and `free`'s own
  work (about 7 200 instructions a task, `callgrind_annotate`); taking from the
  block and emptying it costs a few instructions per allocation.
- **Reusing freed memory costs 3 to 6 points of that**, in every form
  measured: a free does work where the bump block's does none (a count taken
  off a page, or a piece put on a list), and an allocation rounds to a class or
  counts. `pages` is the cheapest form on both workloads, 525 instructions a
  short task above `block`, and has fewer mispredicted branches than `block`.
- **Starting as a bump block does not pay**: `bumpreuse` is 123 instructions
  a short task under `reuse` and 460 a request over it in the long task. The
  frees have to be kept from the start either way, or there is nothing to
  reuse once the block is full; a real switch at the first full block would
  find nothing to switch to.
- **Size classes waste and fragment**: a piece is rounded up to a power of two
  and pieces are not merged again, so a class whose list is empty splits a
  larger piece. `pages` keeps a page whose count is not yet zero: one value
  held for long keeps 4 KiB.
- **Counting a budget over `malloc` costs 2.3%** (400 instructions a task):
  the thread-local count on every allocation, reallocation and free.

## Option F: a bump region per loop turn (#1457)

`benches/taskblock/regions.sh` (20 000 requests, 70 trees; counted
2026-12-10 on `ac0afd7b6` plus this change, release, callgrind
`--branch-sim=yes`, a run of no request subtracted; all four binaries print
the same bytes on every workload). For it `src/pages.rs` and `block` hold
4 MiB (1 024 pages, the free bits in 16 words, pages never cut taken last,
so a task resets only what the last one touched), so that a depth-16 tree
(2 MiB of nodes) fits; the tables above were counted on 64 KiB.

Workloads (`src/workload.rs`): `http` the request of the tables above;
`keep10` / `keep50` one header (2 of 22 allocations) or five headers and the
method (11 of 22) allocated as outliving the turn and held for 16 turns;
`spill` the request plus 1 000 small strings in a 24 KB vector, more than the
16 KiB region; `tree` a complete binary tree of boxed nodes per turn, depth
4, 6, ..., 16 in turn (`benches/game/binary-trees`), built, walked and
dropped. `long` is one task whose loop turns are the requests; without it each
request is a task (`block` runs only those). Peak bytes held: `global` the
bytes asked for and not given back (no `malloc` headers), `block` its bump
offset, `pages` its pages in use, `regions` its region space used plus its
pages in use.

| workload | allocator | instructions / request | mispredicted / request | peak bytes held | instructions / node |
|---|---|---:|---:|---:|---:|
| http | `global` | 17234 | 198.8 | 1648 |  |
| http | `block` | 10753 | 77.8 | 1298 |  |
| http | `pages` | 10943 | 82.8 | 4096 |  |
| http | `regions` | 9756 | 93.2 | 5394 |  |
| long http | `global` | 16706 | 177.7 | 1648 |  |
| long http | `pages` | 10893 | 80.8 | 4096 |  |
| long http | `regions` | 9706 | 91.2 | 5394 |  |
| long keep10 | `global` | 16118 | 157.7 | 6483 |  |
| long keep10 | `pages` | 11061 | 79.2 | 32768 |  |
| long keep10 | `regions` | 10087 | 94.4 | 21178 |  |
| long keep50 | `global` | 15609 | 157.5 | 8028 |  |
| long keep50 | `pages` | 11245 | 84.3 | 32768 |  |
| long keep50 | `regions` | 10957 | 84.2 | 25178 |  |
| spill | `global` | 527355 | 767.2 | 29553 |  |
| spill | `block` | 177035 | 84.9 | 30304 |  |
| spill | `pages` | 225477 | 96.2 | 32768 |  |
| spill | `regions` | 199758 | 100.2 | 86016 |  |
| long spill | `global` | 527472 | 762.8 | 29553 |  |
| long spill | `pages` | 225376 | 94.1 | 28672 |  |
| long spill | `regions` | 199689 | 99.2 | 86016 |  |
| tree | `global` | 7012699 | 39710.8 | 2097688 | 280.9 |
| tree | `block` | 1522804 | 15698.0 | 2097136 | 61.0 |
| tree | `pages` | 2654243 | 23053.7 | 2097152 | 106.3 |
| tree | `regions` | 1403135 | 9509.2 | 2117632 | 56.2 |
| long tree | `global` | 7012691 | 39710.0 | 2097688 | 280.9 |
| long tree | `pages` | 2654110 | 23053.3 | 2097152 | 106.3 |
| long tree | `regions` | 1403060 | 9509.5 | 2117632 | 56.2 |

- **The long task: F is 10.9 % under `pages` on `http`** (9 706 against
  10 893), 8.8 % with 10 % kept, 2.6 % with 50 % kept, 11.4 % on the spill,
  and **47 % on the tree turn**: 56.2 instructions a node against 106.3 for
  `pages`, 61.0 for a bump block per tree (`block`, which still walks the
  tree to drop it) and 280.9 for `malloc`. A region removes about 50
  instructions a node of what `pages` spends allocating and freeing. Set
  against today's Nikaia `binary-trees 16` (about 143 a node, 81 of them
  `Boxed::at` and `Boxed::drop`; Rust 43), that is the drop walk and the
  count per node gone, what is left of allocation being one bump: about 50
  of those 81 is the figure to expect.
- **Short tasks: F does not lose instructions** (9 756 against 10 943 for
  `pages`), but has 10 more mispredicted branches a request (93.2 against
  82.8): each `dealloc` of a region value still runs its address checks,
  which a compiler that emits no free for a region value would not.
- **What it holds**: the region's 16 KiB space on top of the pages (5.4 KB
  used on `http`); on the spill a chunk of 64 KiB (86 KB peak against 29-33
  KB). With values kept, F holds less than `pages` (21-25 KB against 32 KB):
  kept values no longer share pages with the turn's garbage.
- **What the bench cannot show**: here the allocator finds the path from the
  bump space (none while keeping) and the tree is not walked when dropped
  inside a region (`whole`); a compiler decides both statically. Values held
  at task level outside any turn go to `pages`, not to a task region.
- **Verdict: F clearly beats `pages` on the long task (9-11 % on requests,
  47 % on the tree turn) without losing instructions on short tasks, so it
  should be built**; 10 more mispredicted branches a short request and the
  16 KiB region space are its price.

### Built (#3551, ADR-327 D18)

The compiler now builds a turn's boxes in the turn's region (`Boxed::turned`
under a `Turn::start()` guard per loop turn) and leaves out the drop of a
turn value built whole in the turn that holds only memory. Counted
2026-12-10 on `3a5b34256`, callgrind `--branch-sim=yes`:

- **`binary-trees 16`: 76.0 instructions a node** (0.447 mispredicted),
  against 144.4 on the last count (`b78aa57ed`, 2026-12-08) and about 140.7
  with the boxes in the region but still dropped; Rust #5 43.3, so 1.76
  instead of 3.34. The same output, byte for byte.
- **`regions.sh` (20 000 requests, 70 trees)**: the table above again, to
  the instruction on every row but `long keep10` / `long keep50` of
  `global` (16 213 and 15 341, `malloc`'s own variation); the bench's
  allocators are Rust and did not change.
- **The other game programs**: the same generated Rust (no turn value the
  compiler leaves undropped), and the same counts within 1 % but for
  `json-deep` (187.6 against 184.4), whose generated Rust carries no turn
  either.

## Reading it

- **`global` declares the system allocator as the global one**, as the others
  declare theirs. Without a declaration every allocation goes through
  `std`'s default shims (`__rdl_alloc`, `__rdl_realloc`), which are not inlined
  and cost about 420 instructions a task more - a difference of the
  declaration, not of a strategy.
- **`malloc`'s count depends on where the heap starts**: the same binary called
  by another path (`./target/release/global` against its absolute path) moves
  `_int_malloc` and `_int_free` by about 177 instructions a task, because the
  argument vector shifts the heap. The script always calls the same way.
- **Which binary is faster is not only the allocator's**: LLVM inlines the
  workload differently into each binary (the string search is a function of
  its own in `block` and inlined into `run` in `reuse`), so a comparison of single
  functions across binaries misleads; the totals are what is compared.
- **What is not measured here**: a block that is given back to the system when
  a task ends (ADR-327 §6), a task that holds more than one block, values that
  cross from a task into a shared value, and fallible growth of the
  collections themselves (`benches/fallible`).
