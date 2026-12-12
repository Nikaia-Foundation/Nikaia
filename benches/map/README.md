# The reference table: hashbrown in Nikaia with `std::raw`

What "How the map table's uninitialised slot memory is written in Nikaia"
(#3605) decided as the reference (option A, owner, 2026-12-12):
hashbrown 0.17.1's `RawTable` written in Nikaia inside `unsafe`, with
`std::raw` (ADR-pointers-v1), measured against `std`'s map (hashbrown
underneath). It is a program of its own, not `std`'s map.

* `reference.nika`: the table (16-byte groups with `simd::Fixed[u8, 16]`,
  control bytes `EMPTY` 0xFF / `DELETED` 0x80 / the hash's top seven bits,
  the 16 mirrored bytes, triangular probing, the small tables' bucket
  counts and the 7/8 load, the match or the insert slot in one pass,
  hashbrown's erase rule with `Mask.last()`, growth, the in-place rehash of
  tombstones, full buckets walked a group at a time) and the workloads.
* `std_map.nika`: the same workloads over `collections::HashMap`.

The slots are one `raw::alloc` region; the control bytes are a `Vec[u8]`
beside it, because `simd::load` reads a byte list and not a pointer, and a
pointer cannot be cast to another element type yet (`p.cast[U]()` does not
parse). The key is an `i64`: a program outside `std` has no hash of a value,
so `hash_of` is `std`'s Fx round of one word (`runtime/hash.nika`).

## Method

Both programs built by `nikaia build` with `opt-level = 3`,
`codegen-units = 1`, `incremental = false`, the default checks on (no
`remove-*-checks`), run with `user-pool = 1` and `io-method = "blocking"`.
Counted with `valgrind --tool=callgrind --branch-sim=yes` (Ir, mispredicts)
and `valgrind --tool=cachegrind --cache-sim=yes` (D1, LL misses). The
outputs are the same, byte for byte. The totals include the workload
(splitmix64 numbers, the hash).

* `knuc`: 2,000,000 counts over 300,000 `i64` keys (k-nucleotide-like).
* `churn`: 200,000 steps over 5,000 keys, a third of them erases, so
  tombstones fill the table and the in-place rehash runs.

## Figures (2026-12-12, on 763f47b1 plus this program)

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 147,979,421 | | 349,700 | 19,807,175 | 4,412,304 | 282,831 |
| knuc | reference | 286,545,901 | +93.6 % | 349,720 | 85,133,464 | 4,972,338 | 426,771 |
| churn | std (hashbrown) | 16,019,327 | | 176,387 | 1,998,165 | 120,056 | 9,135 |
| churn | reference | 25,683,059 | +60.3 % | 178,632 | 6,040,526 | 125,030 | 9,037 |

By function (knuc, callgrind, self cost):

| Function | Ir | What it is |
| :--- | ---: | :--- |
| `knuc` (the loop, `add` inlined) | 103.1 M | std's whole `main`, hashbrown inlined, is 129.7 M |
| `find_or_insert_index` | 102.6 M | 51 Ir a call: checked `simd::load`, two checked `as` conversions of the hash, overflow-checked probe arithmetic |
| `reserve_one` (`resize` inlined) | 48.2 M | hashbrown's `reserve_rehash` is 16.8 M |
| `insert_index` | 12.8 M | inside hashbrown's `reserve_rehash` |
| `full` | 10.8 M | the full buckets as a `Vec[i64]`; hashbrown's iterator holds no list |

The mispredicts are hashbrown's; the cost is instructions and data
references (4.3 times std's): a count is a whole `Slot` read and written
back (no field of a pointed-to value is reachable), and every step keeps its
checks. A first version took the counting function as `fn(V, V) -> V`
without `sync`: `add` became `async` and counted 348.4 M Ir (+21.6 %) and
130.8 M data references.
