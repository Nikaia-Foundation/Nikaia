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
beside it, because `simd::load` reads a byte list and not a pointer. The
table is generic over its key, `impl Table[K: Key + Eq + Clone, V]`
(ADR-295 D20): a program outside `std` has no hash of a value, so `Key` is
the program's own trait, `hash64`, answered for `i64` by `std`'s Fx round of
one word (`runtime/hash.nika`) and for `String` by the Fx round a byte at a
time. A key is compared and a value counted in place, through the slot as a
place (ADR-pointers-v1 D14): `slots[i].key == key`, `slots[i].value =
plus(slots[i].value, value)`, and the in-place rehash hashes `slots[at].key`
where it stands. A pair is moved whole, with D13's `read` and `write`, only
where it moves: into a grown table, out of `remove` and `take_pairs`, and
between two buckets of the rehash.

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
* `brc` (1brc-like): 1,000,000 readings over 10,000 station names of 3 to 26
  bytes, `String` keys, min, max, sum and count per name; the names in
  order, summed up. `std`'s map counts with `entry(name).and_modify(..)
  .or_insert(..)`, the reference with `add(name, ..)`, which copies the
  name only when it inserts it.

## Figures (2026-12-12, on 5b9a0df2 plus `p[i]`, #3617)

`std`'s map is measured with the fast hash its keys get when the program
reads no command line: `std_map.nika` as committed reads `cli::args()`, and
that alone makes every map of the program keyed (SipHash: knuc 521,655,980
Ir, churn 47,438,116, brc 513,194,474). The rows below set the workload in
the source instead.

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,977,462 | | 350,356 | 19,807,355 | 4,411,488 | 282,779 |
| knuc | reference | 284,844,297 | +89.9 % | 349,805 | 83,434,260 | 4,972,057 | 426,778 |
| churn | std (hashbrown) | 16,149,879 | | 176,300 | 1,999,134 | 119,912 | 9,094 |
| churn | reference | 25,595,131 | +58.5 % | 178,737 | 5,954,996 | 124,861 | 9,039 |
| brc | std (hashbrown) | 310,380,626 | | 1,155,583 | 103,303,178 | 5,706,942 | 41,962 |
| brc | reference | 274,276,423 | -11.6 % | 2,147,296 | 84,217,081 | 5,944,311 | 55,057 |

The `std` rows are those of 3b364c5b; its map is untouched since. Before
`p[i]`, with every slot read and written whole, the reference counted knuc
284,846,619 Ir and 83,434,278 data references, churn 25,597,439 and
5,955,006, brc 272,264,573 and 80,251,673 (the same build on 5b9a0df2): the
place form changes knuc and churn by less than 0.01 %, and brc by +0.7 %
Ir (+4.9 % data references). Rust had already kept the 16-byte pair of
knuc in registers, so the read and write-back cost nothing there.

The generic table costs what the `i64` one did (knuc 286.5 M, churn
25.7 M on 763f47b1). In `brc`, `std` builds an owned `String` for every
`entry(name)` and drops it again when the name is there: allocation and
release are 125 M of its 310 M Ir. The reference copies a name only when
it inserts it, but its byte-at-a-time hash and the `memcmp` of a whole
key (22.5 M Ir) branch on the key's length: twice `std`'s mispredicts,
where `std`'s `hash_bytes` reads a short key as two words.

By function (knuc on 763f47b1, callgrind, self cost):

| Function | Ir | What it is |
| :--- | ---: | :--- |
| `knuc` (the loop, `add` inlined) | 103.1 M | std's whole `main`, hashbrown inlined, is 129.7 M |
| `find_or_insert_index` | 102.6 M | 51 Ir a call: checked `simd::load`, two checked `as` conversions of the hash, overflow-checked probe arithmetic |
| `reserve_one` (`resize` inlined) | 48.2 M | hashbrown's `reserve_rehash` is 16.8 M |
| `insert_index` | 12.8 M | inside hashbrown's `reserve_rehash` |
| `full` | 10.8 M | the full buckets as a `Vec[i64]`; hashbrown's iterator holds no list |

The mispredicts are hashbrown's; the cost is instructions and data
references (4.2 times std's), and it is not the slot: counting in place
through `p[i]` leaves both where they were. By function (cachegrind, knuc
with `p[i]`), the data references are `reserve_one` with `resize` 33.5 M
(19.2 M reads, 14.3 M writes), the loop 24.0 M, `find_or_insert_index`
13.9 M, `insert_index` 3.7 M and `full` 2.5 M; every step keeps its
checks. A first version took the counting function as `fn(V, V) -> V`
without `sync`: `add` became `async` and counted 348.4 M Ir (+21.6 %) and
130.8 M data references.
