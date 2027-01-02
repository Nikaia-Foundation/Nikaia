# sum-blocks

A list of `i64` summed a block at a time with SSE2, up to the first block
whose sum could leave the type. No dependencies, `no_std`, x86-64 only.

```rust
let numbers: Vec<i64> = (0..1000).collect();
// 62 turns of 16 elements are added; the last 8 are the caller's.
assert_eq!(sum_blocks::sum_blocks(&numbers, 0), ((0..992).sum(), 992));
// A large element: nothing of its block is added.
assert_eq!(sum_blocks::sum_blocks(&[i64::MAX; 64], 7), (7, 0));
```

The caller is `nikaia-std`'s `num::sum_blocks`, which the compiler writes into
a loop that only adds the elements of a list
([ADR-checked-sum-blocks-v1](../../../docs/specification/adr/adr-checked-sum-blocks-v1.md)).
What is left over, a block that is not taken or the last elements, that loop
adds itself, each addition checked. On another architecture the plain loop
stays, so this crate is empty there.

## Why no overflow is missed

A block is at most 256 elements. It is added only where the sum before it lies
in `-2^62..2^62` and every element in `-2^53..2^53`, or every element in
`0..2^54`. Every partial sum then lies within `2^62 + 256 * 2^53 < 2^63`, or
below `2^62 + 256 * 2^54 = 2^63` (D1).

## Every `unsafe`, and why it is sound

| where | what | why it holds |
| :--- | :--- | :--- |
| `block_sum`, the load | `_mm_loadu_si128` | reads one pair from `as_chunks::<2>()` of a `[i64; 16]`, exactly its 16 bytes; the load takes any alignment |
| `block_sum`, the rest | `_mm_setzero_si128`, `_mm_set1_epi64x`, `_mm_add_epi64`, `_mm_or_si128`, `_mm_unpackhi_epi64`, `_mm_cvtsi128_si64` | they touch no memory, and SSE2 is part of every x86-64 target |

## What it costs

Instructions of a whole `total(of: ref Vec[i64])` for n elements, as `nikaia
build --release` writes it, x86-64 with SSE2 only, callgrind (2026-12-28):

| n | 0 | 1 | 2 | 3 | 10 | 31 | 47 | 48 | 100 | 1000 | 100000 |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| each addition checked | 4 | 12 | 17 | 22 | 57 | 162 | 242 | 247 | 507 | 5007 | 500007 |
| no negative number | 6 | 14 | 19 | 24 | 59 | 164 | 244 | 188 | 292 | 1953 | 185627 |
| both signs | 6 | 14 | 19 | 24 | 59 | 164 | 244 | 211 | 339 | 2445 | 235236 |
| the first negative at 300 | 6 | 14 | 19 | 24 | 59 | 164 | 244 | 188 | 292 | 2763 | 235554 |
| every element past the limit | 6 | 14 | 19 | 24 | 59 | 164 | 244 | 445 | 810 | 7516 | 750830 |

The compiler calls it from 48 elements on (D3). At 40, a hand-written Rust
loop of the same shape took 211 or 225 instructions with it, against 207
without.

## How it is checked

Its own workspace, so its lock file and its checks are its own:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo +nightly miri test                                     # Stacked Borrows
MIRIFLAGS=-Zmiri-tree-borrows cargo +nightly miri test
```

`scripts/check-unsafe-crates.sh` runs these for every crate under
`crates/unsafe/`, and CI runs that script.
