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

Slots and control bytes are one `raw::alloc` region, as hashbrown's
`TableLayout` makes it (ADR-pointers-v1 D16): `raw::alloc[Slot[K, V]]` of
`buckets` slots plus the `buckets + 16` control bytes rounded up to whole
slots (`raw::size_of[Slot[K, V]]()`), the control bytes right after the
slots. The table keeps the address where the slots end and the control
bytes start, `end`, as hashbrown keeps `ctrl` (#3700); the control bytes are
`end.cast[u8]()`, which a method cuts as a run, `[0..<mask + 17]` (D15),
read by `simd::load` and written by an index, checked against the run's
length, and bucket `i`'s slot is the `i + 1`-th before `end`, as
hashbrown's `bucket(i)` counts it. `end` is never null (#3708): the empty
table has no region and points at one static group of `EMPTY` bytes,
`raw::static_bytes(0xFF, 17).writing()` (ADR-pointers-v1 D17), as
hashbrown's singleton points at `Group::static_empty`, with `mask` and
`growth_left` 0. The table is generic over its key,
`impl Table[K: Key + Eq + Clone, V]`
(ADR-295 D20): a program outside `std` has no hash of a value, so `Key` is
the program's own trait, `hash64`, answered for `i64` by `std`'s Fx round of
one word (`runtime/hash.nika`) and for `String` by the Fx round a byte at a
time. A key is compared and a value counted in place, through the slot as a
place (ADR-pointers-v1 D14): `slot(slots, i)[0].key == key`, `plus(slot(slots,
i)[0].value, value)` with `plus: fn(mut V, V)` changing the held value, and
the in-place rehash hashes the key where it stands. A pair is moved whole,
with D13's `read` and `write`, only where it moves: into a grown table, out
of `remove` and `drain`, and between two buckets of the rehash.

## Method

Both programs built by `nikaia build` with `opt-level = 3`,
`codegen-units = 1`, `incremental = false`, the default checks on (no
`proven-*-checks`), run with `user-pool = 1` and `io-method = "blocking"`.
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

## Figures (2026-12-12, on c541a587, one region, #3639)

`std`'s map is measured with the fast hash its keys get when the program
reads no command line: `std_map.nika` as committed reads `cli::args()`, and
that alone makes every map of the program keyed (SipHash: knuc 521,655,980
Ir, churn 47,438,116, brc 513,194,474). The rows below set the workload in
the source instead. Both are built with `debug = "line-tables-only"`,
which changes no instruction and lets `callgrind_annotate` name the lines.
`std`'s rows are measured again on the same build.

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,980,459 | | 350,405 | 19,807,494 | 4,411,520 | 282,795 |
| knuc | reference, two regions | 221,354,681 | +47.6 % | 349,030 | 43,861,607 | 4,849,969 | 426,728 |
| knuc | reference, one region | 244,378,334 | +62.9 % | 348,346 | 45,794,078 | 4,691,772 | 346,964 |
| churn | std (hashbrown) | 16,150,839 | | 176,331 | 1,998,545 | 119,993 | 9,099 |
| churn | reference, two regions | 23,072,496 | +42.9 % | 178,307 | 3,980,931 | 123,181 | 8,997 |
| churn | reference, one region | 26,798,611 | +65.9 % | 179,118 | 4,141,631 | 122,092 | 9,223 |
| brc | std (hashbrown) | 316,152,242 | | 1,135,743 | 105,075,926 | 5,707,125 | 41,966 |
| brc | reference, two regions | 277,022,367 | -12.4 % | 2,150,961 | 77,020,391 | 5,941,162 | 55,043 |
| brc | reference, one region | 260,567,034 | -17.6 % | 2,123,872 | 73,057,287 | 5,936,179 | 54,453 |

"Two regions" is the reference of ff384736 (slots in `raw::alloc`, control
bytes in a `Vec[u8]`), built by the same compiler. One region takes 19 %
of knuc's last-level misses away (the control bytes sit next to the slots
they guard, and a resize allocates once) and 5 % of brc's data references,
where the whole table is inlined into the loop. In knuc and churn it costs
Ir: every method makes the run again (`mask + 1` and `mask + 17`, both
checked, the pointer moved past the slots), and `set_ctrl` and `fixed`,
grown by that, are no longer inlined into the probe and the growth
(17.4 M and 11.4 M Ir inclusive in knuc). What a proof can drop there is
the subject of "A type invariant over a list's length is not proved after a
write to one of its elements" (#3636) and "simd::load from a Vec[u8] is
never a proof candidate" (#3637).

The figures of ff384736, on its own build: knuc 241,768,432 Ir and
48,587,754 data references, churn 23,074,415 and 3,981,649, brc
277,030,003 and 77,021,960. Before that round the reference counted knuc 284,840,694 Ir and 83,432,929 data
references, churn 25,592,340 and 5,954,398, brc 274,104,330 and 84,008,960
(the same build). Two differences from hashbrown's growth were the table's
own: `add` called `reserve_one` for every key and the check of
`growth_left` stood inside it, so 2,000,000 calls paid a call and the
prologue of a function `resize` was inlined into (34 M Ir in knuc, where
hashbrown inlines `reserve`'s comparison and keeps the cold
`reserve_rehash` out of line); and `resize` walked a `Vec[i64]` of the full
buckets that `full` built first (9.1 M Ir with its growth and iteration),
where hashbrown walks the groups' bitmasks. Both are hashbrown's now.

In `brc`, `std` builds an owned `String` for every `entry(name)` and drops it
again when the name is there: allocation and release are 125 M of its 310 M
Ir. The reference copies a name only when it inserts it, but its
byte-at-a-time hash and the `memcmp` of a whole key branch on the key's
length: twice `std`'s mispredicts, where `std`'s `hash_bytes` reads a short
key as two words.

By function (knuc, two regions, ff384736, callgrind, inclusive):

| Function | Ir | What it is |
| :--- | ---: | :--- |
| `find_or_insert_index` | 107.6 M | checked `simd::load`, two checked `as` conversions of the hash, overflow-checked probe arithmetic |
| `reserve_rehash` (`resize` and `insert_index` inlined) | 22.6 M | hashbrown's `reserve_rehash` is 17.8 M (0.17.2) |
| `take_pairs` | 9.8 M | the full buckets as a `Vec[i64]`, then the pairs moved out |

What is left of the growth gap (4.8 M Ir for 458,748 moves) is checks
hashbrown does not make: the cut check of `simd::load` on the new table's
control bytes (3.3 M), the bounds checks of the two control-byte writes of
`set_ctrl` and of the read in `fixed` (2.9 M) and the checked `as`
conversions of the hash (1.0 M). A proof cannot drop them: `simd::load`
from a list is proved only for an `Array[u8, N]` of a constant length, and
the table's rule `ctrl.len() == mask + 17`, written as a type invariant
(ADR-369), is not proved at the end of a method that writes an element of
`ctrl`. The rest is even or in the reference's favour: the `memset` of the
new control bytes is 1.05 M on both sides, the pair moves 2.8 M against
hashbrown's 4.2 M.

## The table's rules (2026-12-13, on 12ff9a2c, #3605 step 5)

`Table` states its rules (ADR-369): `mask >= 0 && mask < (1 << 40)` and
`items >= 0 && items <= mask + 1`. `table_of` refuses a bucket count
outside 1 to 2^40 with the empty table, and the probe stride is masked,
`stride = (stride + 16) & mask`, which visits the same buckets as
hashbrown's, since a probe ends before it has seen every group. Three
tests never leave and give the prover what the table's structure knows:
`add` returns where `items > mask` (a free bucket was found, so there is
room), `remove` where `items < 1` (the key was found), and `resize` frees
the new region and returns where it is smaller than `items`
(`buckets_for(cap)` holds `cap` items). `items` is raised before
`set_ctrl`, and lowered before the erase, so the rule holds at each call.
Every claim of the rules is proved (`nikaia check --asserts`: 144 proved,
none checked), with ADR-369 D7 (the rule as a loop's invariant in
`rehash_in_place` and `resize`) and a `let mut` of a call's result read
through its fields (`grown` in `resize`).

`nikaia check --bounds`: 23 operations outside the rules' own lines are
proved, 8 before. Proved now: `mask + 1` in `control`, `resize`,
`rehash_in_place` and `take_pairs`, `items + 1` and `items - 1`, and
`buckets - 1`, `buckets + 16` in `table_of`. Still checked: the 15
`mask + 17` that cut the control bytes, the 3 cuts and the 10 `simd::load`
and `simd::store` over them, and the probe's `stride + 16` and
`pos + stride`, for which no loop invariant is found.

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,982,377 | | 350,448 | 19,808,060 | 4,411,693 | 282,835 |
| knuc | reference, no rules (c541a587) | 244,378,334 | +62.9 % | 348,346 | 45,794,078 | 4,691,772 | 346,964 |
| knuc | reference, rules | 247,053,791 | +64.7 % | 348,419 | 40,128,260 | 4,692,521 | 346,989 |
| churn | std (hashbrown) | 16,152,890 | | 176,368 | 1,999,117 | 120,079 | 9,144 |
| churn | reference, no rules (c541a587) | 26,798,611 | +65.9 % | 179,118 | 4,141,631 | 122,092 | 9,223 |
| churn | reference, rules | 27,106,469 | +67.8 % | 180,648 | 4,141,636 | 122,230 | 9,237 |
| brc | std (hashbrown) | 294,617,447 | | 1,149,800 | 103,009,521 | 5,707,066 | 41,999 |
| brc | reference, no rules (c541a587) | 256.82 M | -12.8 % | | | | |
| brc | reference, rules | 258,199,394 | -12.4 % | 2,128,105 | 72,944,333 | 5,935,578 | 54,469 |

The rules cost 1.1 % of knuc's and churn's Ir and 0.5 % of brc's: the
masked stride and the three tests, while the checks they were to drop
stay. knuc's data references fall by 12 %. The no-rules brc row is the
figure the step before quoted (256.82 M Ir), without its other counts.

## The checks the rules were to drop (2026-12-13, #3605 step 6)

Three compiler defects kept them, none the table's own code:

* a call of a method of the program's own generic type (`self.control(slots)`
  in `impl Table[K, V]`) found no frame, so the walk took it as changing
  every field of `self` and the rule given at the entry was lost past it:
  all 15 `self.mask + 17` are proved now;
* the length of a cut was no fact: `let ctrl = run[0..<mask + 17]` now
  holds `ctrl.len() == mask + 17`, and `run[a..<b][i]` reads inside where
  `0 <= i < b - a` (ADR-prover-walk-v1 D1), which proves the probe's
  `pos + stride`, 8 of the 10 `simd::load` and `simd::store`, the writes of
  `set_ctrl` and one of the 3 control-run cuts;
* a proved `run[i] += x` and a proved `simd::store` into a `mut` cut were
  emitted as `&mut run`, which rustc refuses for a binding that is the
  `&mut` already (NK1343): both are lent on, `&mut *run`, as the plain
  write was.

`nikaia check --bounds`: 15 of 21 indexes proved (0 before) and 123 of 154
operations (95). Still checked: the 3 `stride + 16`, whose
`(stride + 16) & mask` no loop invariant is found for (ADR-prover-loops-v1 D5: a
literal mask too), `simd::load(ctrl, index)` and `index - 16` in `remove`,
of a value `?? return` takes out (#3284, no decision yet), and the cuts in
`add` and `rehash_in_place` indexed by a method's result
(`find_or_insert_index`, `insert_index`), whose range against `mask` no
found relation gives.

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,982,377 | | 350,448 | 19,808,060 | 4,411,693 | 282,835 |
| knuc | reference, rules (12ff9a2c) | 247,053,791 | +64.7 % | 348,419 | 40,128,260 | 4,692,521 | 346,989 |
| knuc | reference, checks proved | 195,769,722 | +30.5 % | 348,091 | 24,380,814 | 4,691,711 | 346,970 |
| churn | std (hashbrown) | 16,152,878 | | 176,366 | 1,999,117 | 120,079 | 9,144 |
| churn | reference, rules (12ff9a2c) | 27,106,469 | +67.8 % | 180,648 | 4,141,636 | 122,230 | 9,237 |
| churn | reference, checks proved | 20,994,814 | +30.0 % | 175,988 | 2,878,801 | 122,096 | 9,218 |
| brc | std (hashbrown) | 294,617,447 | | 1,149,800 | 103,009,521 | 5,707,066 | 41,999 |
| brc | reference, rules (12ff9a2c) | 258,199,394 | -12.4 % | 2,128,105 | 72,944,333 | 5,935,578 | 54,469 |
| brc | reference, checks proved | 258,758,110 | -12.2 % | 2,121,562 | 73,553,642 | 5,934,743 | 54,433 |

knuc loses 20.8 % of its Ir and 39 % of its data references, churn 22.5 %
and 30 %; brc, whose table is inlined into the loop and whose cost is the
byte-at-a-time hash and the key compare, stays within 0.2 %.

## Masked values in loops and returns (2026-12-13, #3605 step 7)

Two prover gains: a loop that sets a name to `e & m` (`e % m`) keeps
`0 <= x <= m` (`0 <= x < m`) where `m` is known not below zero (#3682), and
a call that returns `h & mask` after `mask < 0` returned is at most `mask`
for its caller (#3683). Of the checks left after step 6, `stride + 16` in
`insert_index` is proved now. Still checked: the `stride + 16` of
`find_or_insert_index` and `find`, whose loop body holds a `for` with a
`return` in it, so the loop's record is not built and no candidate is
proposed; and the cuts in `add` and `rehash_in_place` indexed by
`find_or_insert_index` and `insert_index`, which are refused as a list of
lists, whose inner lengths the walk does not know (#385), not for a missing
bound of the index (and `Table[K, V]` is generic, whose methods the found
relations do not walk).

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,982,377 | | 350,448 | 19,808,060 | 4,411,693 | 282,835 |
| knuc | reference, checks proved (step 6) | 195,769,722 | +30.5 % | 348,091 | 24,380,814 | 4,691,711 | 346,970 |
| knuc | reference, masked values | 195,771,804 | +30.5 % | 348,186 | 24,381,535 | 4,691,698 | 346,972 |
| churn | std (hashbrown) | 16,152,878 | | 176,366 | 1,999,117 | 120,079 | 9,144 |
| churn | reference, checks proved (step 6) | 20,994,814 | +30.0 % | 175,988 | 2,878,801 | 122,096 | 9,218 |
| churn | reference, masked values | 20,994,801 | +30.0 % | 176,008 | 2,878,797 | 122,089 | 9,210 |
| brc | std (hashbrown) | 294,617,447 | | 1,149,800 | 103,009,521 | 5,707,066 | 41,999 |
| brc | reference, checks proved (step 6) | 258,758,110 | -12.2 % | 2,121,562 | 73,553,642 | 5,934,743 | 54,433 |
| brc | reference, masked values | 259,745,656 | -11.8 % | 2,120,968 | 73,596,360 | 5,934,828 | 54,433 |

The proved `stride + 16` runs only on a rehash's probe, so knuc and churn
stay within 0.01 %. brc's 0.4 % more Ir is not traced: `insert_index` runs
only on a rehash there too, so the cause is suspected outside the table (a
change of `std` since step 6), which a callgrind diff by function would
settle.

## The bench's own costs against hashbrown (2026-12-13, #3700)

Five costs the comparison with hashbrown named in the table's own code, each
changed as its own commit and measured on that commit's build. The start is
`develop` at 2a92c1da, whose compiler counts knuc 25 M Ir below step 7's
row, with the same table. Each figure is Ir; the outputs are the same, byte
for byte.

| Step | knuc | churn | brc |
| :--- | ---: | ---: | ---: |
| start (2a92c1da) | 171,418,796 | 18,226,838 | 257,869,465 |
| 1. the control address kept in the table (`end`) | 170,021,117 | 17,751,170 | 250,801,088 |
| 2. `growth_left` tested only on the insert path | 167,864,745 | 17,656,960 | 250,819,489 |
| 3. the probe's result a found flag and the bucket | 158,955,635 | 17,163,452 | 250,799,537 |
| 4. the pairs handed out where they stand (`drain`) | 156,187,712 | 16,927,334 | 250,815,379 |
| 5. brc's `Stats` merged in place | 156,187,742 | 16,927,350 | 245,948,716 |
| change | -8.9 % | -7.1 % | -4.6 % |

1. **The control address** (issue: 6.0 M in knuc; measured 1.4 M, churn 0.5
   M, brc 7.1 M). Kept as a second nullable field beside `slots`, it cost
   1.4 M more in knuc (one more null test per `add`, 2.0 M more branches);
   the two pointers in one nullable struct are refused, since a struct is
   never copied (NK2105). So the table keeps only the address between the
   slots and the control bytes, typed as a slot's, and the slots run back
   from it, as hashbrown's do. A pointer of `u8` alone leaves `Table[K, V]`
   with no field of `K` or `V`, which rustc refuses (NK1343). The layout
   brings knuc's last-level misses to `std`'s (below). `slot`'s `-1 - i` is
   one new checked operation of `--bounds` (30, from 29).
2. **`growth_left`** (issue: 4.0 M; measured 2.2 M in knuc, churn 0.1 M, brc
   even). `add` probes first and tests the room only where a new key fills an
   empty bucket, as hashbrown's `insert` does; `insert_grown`, out of line,
   grows and puts the key in its probe's first free bucket, with no second
   probe and no recursive `add`. Called from two places, it cost brc 6.0 M
   (inlined twice into the loop); from one, brc is even.
3. **The probe's result** (issue: 4.6 M; measured 8.9 M in knuc, churn 0.5
   M, brc even): `(true, index)` or `(false, index)`, hashbrown's `Ok` and
   `Err`, instead of `-1 - index` and `found >= 0`.
4. **The pairs where they stand** (issue: 1.5 M; measured 2.8 M in knuc,
   churn 0.2 M, brc even): `drain(each)` walks the groups as `take_pairs`
   did and hands each pair to `each`, which changes what it captures; brc
   pushes them into the list it sorts. A walk as a generic `impl Iterator`
   type, `for pair in table.pairs()`, costs more than the `Vec` did: knuc
   169.4 M with a group's mask in the walk (each lane cleared with a vector
   compare, ADR-377 D5 reads no mask as a number) and 168.1 M with a byte at
   a time, since its `next` is not inlined into the loop. That walk needed a
   compiler fix first: a generic type with `impl Iterator` was no sequence
   (`collect()` NK1245, a `for` NK1343).
5. **`Stats` in place** (issue: 9.9 M; measured 4.9 M in brc): `add` takes
   `plus: fn(mut V, V)`, which changes the held value, and brc's
   `fn(mut a, b) { a.merge(b) }` sets `min` and `max` only where they move
   and adds the sum and count; knuc and churn add in place. brc's data
   references fall by 6.9 M.

Against `std`, on the same build:

| Workload | Table | Ir | vs std | mispredicts | D refs | D1 misses | LL misses |
| :--- | :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,987,698 | | 350,583 | 19,809,244 | 4,411,764 | 282,857 |
| knuc | reference, start | 171,418,796 | +14.3 % | 348,262 | 20,982,297 | 4,691,845 | 347,058 |
| knuc | reference, five steps | 156,187,742 | +4.1 % | 347,569 | 19,485,521 | 4,410,337 | 282,906 |
| churn | std (hashbrown) | 16,160,331 | | 176,529 | 2,000,302 | 120,218 | 9,181 |
| churn | reference, start | 18,226,838 | +12.8 % | 178,236 | 2,200,587 | 122,169 | 9,293 |
| churn | reference, five steps | 16,927,350 | +4.7 % | 178,487 | 2,008,108 | 120,333 | 9,231 |
| brc | std (hashbrown) | 294,715,564 | | 1,142,378 | 103,256,739 | 5,706,948 | 42,023 |
| brc | reference, start | 257,869,465 | -12.5 % | 2,120,668 | 73,893,737 | 5,936,505 | 54,524 |
| brc | reference, five steps | 245,948,716 | -16.5 % | 2,211,452 | 66,972,125 | 5,935,955 | 54,521 |

brc's mispredicts move with each build's code layout, not with one step:
2,120,521 after step 1, 2,429,693 after 2, 2,124,722 after 3, 2,432,110
after 4 and 2,211,452 after 5; the cause is not traced.

## The empty table points at a static group (2026-12-13, #3708)

`end` was `raw::PointerMut[Slot[K, V]]?`, `null` for the empty table, and
every method began with `self.end ?? return`. It is now never null: the
empty table points at a static run of 17 `EMPTY` bytes (ADR-pointers-v1
D17; 17, not 16, since a table of one bucket cuts its control bytes as
`[0..<mask + 17]`). A lookup there finds nothing, and the first insert finds
the bucket `EMPTY` with `growth_left` 0 and grows, so the group is never
written; `resize` and `drain` test `is_empty_singleton()` (`mask == 0`,
every region has at least 4 buckets) and never free it, and `insert_grown`
leaves where no memory was had. `--asserts` proves all 180 points (182
before, the same rules), `--bounds` proves 15 of 21 indexes and 150 of 174
operations (150 of 175 before).

Both tables built by the same compiler (develop 89d3c1ad plus #3708's
`std::raw` change), as in *Method*; the outputs are the same as `std`'s,
byte for byte. Mispredicts are conditional plus indirect.

| Workload | Table | Ir | vs std | mispredicts |
| :--- | :--- | ---: | ---: | ---: |
| knuc | std (hashbrown) | 149,987,228 | | 350,626 |
| knuc | reference, nullable `end` | 164,346,106 | +9.6 % | 347,529 |
| knuc | reference, static group | 156,645,880 | +4.4 % | 347,796 |
| churn | std (hashbrown) | 16,159,874 | | 176,540 |
| churn | reference, nullable `end` | 16,920,135 | +4.7 % | 178,427 |
| churn | reference, static group | 16,457,159 | +1.8 % | 178,472 |
| brc | std (hashbrown) | 294,715,139 | | 1,142,394 |
| brc | reference, nullable `end` | 245,944,533 | -16.5 % | 2,211,142 |
| brc | reference, static group | 236,971,830 | -19.6 % | 2,221,990 |

The static group saves 4.7 % of knuc's Ir, 2.7 % of churn's and 3.6 % of
brc's: the null test of every `add` and lookup goes, and with it a branch
per call. The nullable rows of churn and brc are within 0.05 % of step 5
above; knuc's counts 164.3 M on this build against step 5's 156.2 M, which
is not traced (a change of the compiler since f96eda6c is suspected; a
callgrind diff by function on both builds would settle it). The issue's
figure, 161.6 M against 195.8 M, came from a scratch variant on an older
build and is not comparable.

## std's map on the Nikaia table (2026-12-13, #3754, stopped)

`runtime/table.nika` is the reference made `std`'s: generic over the element
`T` (the map's `(K, V)`), each lookup taking the key's hash and an equality,
each growth a hasher, as hashbrown's `HashTable` does, with the entry,
`insert_unique`, erase, `shrink_to`, `clone`, `clear` and a walk in bucket
order. `map.rs` over it keeps every map, block and budget test of
`tests/compiler` unchanged (271 programs, iteration order included), but
counts more instructions in every map workload, past #3754's 5 % line, so
`map.rs` stays on hashbrown and the switch waits on a local branch
(`wip/3754-map-on-table`, ahead of the commit that added the table).

Method as above (`opt-level = 3`, one codegen unit, `incremental = false`,
`io-method = "blocking"`, callgrind Ir), `std` before at 4561532e
(hashbrown), after with `map.rs` over the table at f93cdfc1; `benches/brc`
by `brc.nika -- 1000000 --tsv` (one core), `benches/game` by `game.nika`
(Ir per unit). The `brc` and game rows were counted on the table's first
form, before its methods took `slots` and `control` as the reference's do;
on it the `std_map.nika` rows were knuc 196,595,193, churn 20,625,922 and
brc 316,159,509. The outputs are the same, byte for byte.

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,989,474 | 194,941,318 | +30.0 % |
| `std_map.nika` churn | 16,159,864 | 21,085,819 | +30.5 % |
| `std_map.nika` brc | 294,671,715 | 320,692,645 | +8.8 % |
| `examples/1brc.nika`, 1 unit | 149,569,360 | 172,431,234 | +15.3 % |
| `benches/brc/naive.nika`, 1 unit | 372,169,795 | 416,833,491 | +12.0 % |
| game k-nucleotide (per letter) | 278.2 | 354.9 | +27.6 % |
| game binary-trees (per node) | 76.4 | 76.4 | 0 |

The cost is the probe, inlined into each caller (knuc's `main`: 185.6 M Ir
of its own against hashbrown's 131.7 M, conditional branches 23.3 M against
10.2 M): the checks the reference's rules let the prover drop stay.
`nikaia check --bounds` proves 9 of the table's 21 indexes and 12 of its 90
operations (the reference: 15 of 21, 123 of 154). The rules
(`0 <= mask < 2^40`, `0 <= items <= mask + 1`) are not written: a call of
the `hasher` parameter in `resize` and `rehash_in_place`, which a generic
table needs where the reference called its key's own `hash64`, drops every
field of `self` for the prover, and no rule holds past it.

## Linear probing against hashbrown (2026-12-13, f13f396a8, #3549 item 1)

[`linear.nika`](linear.nika): a power-of-two table of (hash, key, value)
slots, linear probing, the full hash compared before the key, growing at
50 % load, against `std`'s map, 1,000,000 readings over 413 and over
100,000 byte-run keys. Both sides hash and compare with
`runtime/hash.nika`'s functions and search once per length class. Built as
a project (`src/main.nika`, `[trust] args = true`, the manifest of
`benches/brc/brc.nika`: `opt-level = 3`, `codegen-units = 1`, proven checks
removed), run with `user-pool = 1` and `io-method = "blocking"`, counted
with `valgrind --tool=callgrind --branch-sim=yes`. Per row is the total less
the `none` run of the same key count (the names and the readings alone:
38,944,176 Ir at 413 keys, 154,953,417 at 100,000). All outputs agree.

| Keys | Table | Ir | Ir/row | mispredicts | mispredicts/row |
| :--- | :--- | ---: | ---: | ---: | ---: |
| 413 | `std`, `HashMap[ref Bytes, Stats]`, `entry` | 110,342,217 | 71.4 | 354,720 | 0.34 |
| 413 | `std`, `HashMap[Bytes, Stats]` (the table's key type) | 113,816,061 | 74.9 | 357,003 | 0.35 |
| 413 | linear, 1024 buckets (40 % load) | 105,475,597 | 66.5 | 886,872 | 0.88 |
| 413 | linear, 2048 buckets (20 % load) | 102,535,574 | 63.6 | 570,762 | 0.56 |
| 100,000 | `std`, `HashMap[ref Bytes, Stats]`, `entry` | 240,028,841 | 85.1 | 1,485,480 | 0.99 |
| 100,000 | `std`, `HashMap[Bytes, Stats]` | 251,357,907 | 96.4 | 1,621,566 | 1.13 |
| 100,000 | linear, growing from 1024 buckets | 280,635,231 | 125.7 | 2,346,443 | 1.86 |

At 413 keys the probe saves 8 Ir a row against the same key type (hashbrown's
group load, compare and bitmask, about 25 Ir, against about 12), but the
compare of the full hash is a branch the table's collisions make
unpredictable: 0.53 more mispredicts a row at 40 % load (`sh == h && ...`,
about 0.55 a row of them), 0.21 at 20 %. At 100,000 keys the table loses 29 Ir
and 0.73 mispredicts a row; pre-sized to 262,144 buckets it still counts
264,415,476 Ir and 2,267,780 mispredicts, against 242,866,363 and 1,633,317
for `std` pre-sized to 100,000. So the table wins on neither size, and the
type (`HashMap[ref Bytes, Stats]` in both) cannot tell them apart: item 2 of
#3549 is not built.

## The table's rules written, the switch measured again (2026-12-14, #3754)

With "The prover drops every field of `self` after a call of a function
parameter" (#3764) fixed, `runtime/table.nika` states the reference's rules
(`0 <= mask < 2^40`, `0 <= items <= mask + 1`). Two changes let them stand:
`copy` builds its result as one literal, since a write to a field of a table
other than `self` takes the rules out of every method's entry facts (ADR-369
D3, `tr_changed_outside`); and `shrink_to` with no items goes through
`resize`, which leaves the same fresh table hashbrown's `with_capacity` does.
`nikaia check --asserts` proves all 222 claims; `--bounds` proves 18 of the
table's 24 indexes (9 before; the reference 15 of 21) and 184 of 205
operations. Still checked: `ctrl[i]` in `set_ctrl` and `ctrl[index]` in
`fixed` (parameters no caller bounds), the two cuts indexed by a method's
result (#385), `simd::load(ctrl, index)` in `remove_at` (a `pub` function's
parameter) and the cursor's `simd::load(ctrl, self.at)`.

`map.rs` over the table (the patch kept in #3754) against hashbrown, both
built by the same compiler (develop bbee7646 with the emitter fix of this
round, dd57b861), `std` before as a `git archive` of HEAD through `NIKAIA_SYSROOT`.
Each program is built as a project with `opt-level = 3`, `codegen-units = 1`,
`incremental = false`, `optimization = "skip-free-at-exit:on"` and the proven
checks removed. It runs with `user-pool = 1` and `io-method = "blocking"`,
counted by callgrind. `std_map.nika` has its workload set in the source,
so no `cli::args()` makes the maps keyed. 1brc and naive read 1,000,000 rows
(`target/brc-bench/measurements-1000000.txt`), k-nucleotide reads
`target/game-bench/out/k-nucleotide.input`, and binary-trees runs at 16. The
outputs are the same, byte for byte.

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,979,621 | 161,337,306 | +7.6 % |
| `std_map.nika` churn | 16,149,978 | 18,067,301 | +11.9 % |
| `std_map.nika` brc | 297,736,921 | 311,636,748 | +4.7 % |
| `examples/1brc.nika` | 149,500,018 | 155,562,680 | +4.1 % |
| `benches/brc/naive.nika` | 372,153,485 | 419,980,969 | +12.9 % |
| game k-nucleotide (whole run) | 1,169,055,860 | 1,181,778,486 | +1.1 % |
| game binary-trees 16 (whole run) | 1,172,321,348 | 1,172,321,338 | 0 |

The rules take knuc from +30 % to +7.6 % and churn from +30.5 % to +11.9 %;
three workloads are still past the 5 % line, so `map.rs` stays on hashbrown.
Where the rest goes (callgrind by source line, `debug = "line-tables-only"`):

* knuc: the table's lines, inlined into `main`, count 32.8 M. Conditional
  branches go up 3.9 M (13.2 M to 17.1 M): the checked `ctrl[index]` of `fixed`
  (0.76 M branches), `insert_at`'s guard `items > mask || index < 0 || index >
  mask`, which hashbrown does not have (3.3 M Ir), and `insert_index` out of
  line on each new key (6.1 M Ir, 300,000 calls).
* churn: `insert_index` out of line (0.94 M Ir) and 1.0 M more in `main`.
* naive: the table's own lines count 13.9 M against hashbrown's `raw.rs`'s
  12.2 M. The rest of the +47.8 M lies in the code around the map: the
  program's split (`str/pattern.rs` 29.0 M against 16.0 M, `str/iter.rs`
  15.0 M new), `runtime/hash.nika` (25.6 M against 19.7 M) and a `memcmp`
  call (10.1 M) that hashbrown's build inlined. The loop with the Nikaia
  probe in it inlines less.

## The table tuned, the switch measured again (2026-12-14, #3754)

The table's checks on its hot paths are now proved or gone:

* `fixed` and `set_ctrl` state their index as a precondition, `0 <= i <= mask`,
  proved at every call: the probe's bucket is a mask of the hash by `mask`,
  and the assert prover and the bounds walk now bound `a & m` by `m` where
  one side is read, a call's result on the other side too (the commit
  before this one). Where the bucket comes out of a loop the walk builds no
  record for (`find_or_insert_index`'s `insert`) or out of `insert_index`,
  it is masked once more, which changes no value.
* `insert_index` is inlined, as hashbrown's `find_insert_index` is; the
  growth on a full table is `insert_grown`, out of line.
* `slot` computes `-1 - i` as `!i`, which cannot overflow (hashbrown's
  `ptr.sub(i + 1)`); `remove_at` is inlined, as hashbrown's `erase` is, and
  reads its two groups at the masked bucket.
* `insert_at` keeps its guard: an `assert` at the top of a `mut self` method
  reads fields the body changes, which the prover takes for no precondition
  (`prover_walk.nika`, *No precondition reads them*, #2816), and a `pub`
  method's precondition may not name private fields (ADR-269 D16).

`nikaia check --bounds`: 23 of the table's 24 indexes proved (18 before; the
reference 15 of 21), 184 of 200 operations; left is the cursor's
`simd::load(ctrl, self.at)`. `--asserts` proves all 216 claims, two of them
preconditions proved at every call.

`map.rs` over the table (the patch kept in #3754) against hashbrown, as the
section before: `std` before as a `git archive` of HEAD (bee8ec24) through
`NIKAIA_SYSROOT`, after as the same with the patch and the tuned table, both
built by the compiler of the commit before this one. V1 is the first three
points (the preconditions of `fixed`, `insert_index` inlined); V2 all of them.
The outputs are the same, byte for byte.

| Workload | hashbrown | table, rules (da406960) | V1 | V2 |
| :--- | ---: | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,970,525 | 161,325,968 (+7.6 %) | 151,596,289 (+1.1 %) | 154,697,728 (+3.2 %) |
| `std_map.nika` churn | 16,140,847 | 18,064,972 (+11.9 %) | 17,273,879 (+7.0 %) | 16,663,348 (+3.2 %) |
| `std_map.nika` brc | 297,733,133 | 311,630,598 (+4.7 %) | | 312,442,757 (+4.9 %) |
| `examples/1brc.nika` | 149,557,083 | | 155,363,991 (+3.9 %) | 155,247,354 (+3.8 %) |
| `benches/brc/naive.nika` | 372,147,651 | 419,972,993 (+12.9 %) | 408,684,562 (+9.8 %) | 410,568,318 (+10.3 %) |
| game k-nucleotide | 1,168,979,436 | 1,181,721,737 (+1.1 %) | | 1,076,911,299 (-7.9 %) |
| game binary-trees 16 | 1,172,314,342 | 1,172,314,342 | | 1,172,315,433 |

naive is still past the 5 % line, so `map.rs` stays on hashbrown. Its
table lines now count less than hashbrown's (13.1 M against `raw.rs`,
`util.rs` and `bitmask.rs`'s 18.6 M, V1, `debug = "line-tables-only"`).
The rest lies in the code around the map loop, which the table's build
compiles otherwise: `str/pattern.rs` 25.0 M against 16.0 M, `str/iter.rs`
11.0 M against 3.0 M, `cmp.rs` 15.1 M against 7.8 M and a `memcmp` called
once a row (10.1 M), which hashbrown's build does not call. Which inlining
decision moves them is not traced; a build of naive with the table's
`@inline(always)` methods as `@inline` hints (hashbrown's `find_entry`,
`find_or_find_insert_index` and `insert` are hints, and `map.rs`'s
`with_key!` instantiates `find` five times, once per text class) would
settle whether it is their size. knuc's V2 counts 3.1 M more than V1 with
1.06 M fewer conditional branches; the cause is not traced either.

## naive's extra work traced (2026-12-15, #3754)

naive built with the switch and without it (`debug = "line-tables-only"`,
otherwise as above; `std` before a `git archive` of e5b23d634c, after the same
with the patch), counted by callgrind, `--tree=caller` and per instruction:

* **The per-row `memcmp` is `str::lines()`'s.** The switched build calls
  `bcmp` 1,000,000 times from `CharSearcher::next_match`
  (`core/src/str/pattern.rs:463`, the `slice == utf8_encoded[..utf8_size]`
  compare), reached through `Lines::next` at the program's `for line in
  data.lines()`; hashbrown's build compares one byte inline. The searcher's
  length is no longer a known constant, because its state lives on the stack.
* **The cause is the growth path inlined into the loop.** `insert_grown`,
  `reserve_rehash`, `resize` and `rehash_in_place` had no symbol in the
  switched binary: all of them were inlined into `__nikaia_main`, where
  hashbrown keeps `reserve_rehash` out of line (`#[cold]
  #[inline(never)]`). `table.nika` now marks `insert_grown` and
  `reserve_rehash` `@inline(never)`. naive goes from 407,377,054 to
  394,065,927 (hashbrown 370,133,140): the `bcmp` call is gone and
  `str/pattern.rs` counts 17.0 M against hashbrown's 16.0 M.
* Turning the table's `@inline(always)` lookups (`find`,
  `find_or_insert_index`, `insert`, `insert_at`) into `@inline` hints
  changes nothing: 394,065,927 again.
* **The +23.9 M left has no single caller.** Conditional branches are the same
  in both builds (88.57 M), so it is all straight-line code. Per instruction:
  the loop keeps the `lines()` state and the entry's flag on the stack
  (`0x48(%rsp)`, `0xc0(%rsp)`, `0x130(%rsp)`, `0x138(%rsp)`), where
  hashbrown's build keeps them in registers, and `and_modify` works out the
  bucket's address again from its index (`not`, `lea`, `add`), where
  hashbrown keeps the bucket pointer `find` returned. By line: `same_text`'s
  `n != len` +3.7 M, `slot` +3.0 M, `find`'s `eq` call +4.7 M, core's
  primitive `eq` +6.7 M.

All seven workloads, hashbrown against the table with the growth out of line
(`opt-level = 3`, one codegen unit, outputs byte for byte the same):

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,977,959 | 150,691,170 | +0.5 % |
| `std_map.nika` churn | 16,148,281 | 16,667,527 | +3.2 % |
| `std_map.nika` brc | 296,544,846 | 312,665,198 | +5.4 % |
| `examples/1brc.nika` | 149,496,934 | 155,287,232 | +3.9 % |
| `benches/brc/naive.nika` | 370,134,291 | 394,067,730 | +6.5 % |
| game k-nucleotide | 1,169,147,705 | 1,174,970,153 | +0.5 % |
| game binary-trees 16 | 931,659,278 | 931,659,286 | 0 |

naive and `std_map.nika` brc are past the 5 % line, so `map.rs` stays on
hashbrown. What is left is the next step: a lookup that hands back the
bucket's pointer as hashbrown's `Bucket` does, so the entry does not work it
out again, and fewer values live across the map call in the caller's loop.

## The bucket handed back, measured in the repository (2026-12-15, on 07d4a6e7, #3754)

`measure.nika` builds the seven workloads against two copies of `std` as the
working tree has it, one with `switch.patch` applied (`map.rs` over the
table, `hashbrown` gone from `Cargo.toml` and `Cargo.lock`), counts each with
callgrind and prints the table below (method above: `opt-level = 3`, one
codegen unit, `incremental = false`, one thread, `io-method = "blocking"`;
k-nucleotide on fasta's output at 250000, so its figures are not the
earlier sections'). The outputs are the same, byte for byte.

`find`, `find_or_insert` (was `find_or_insert_index`) and `insert` of
`runtime/table.nika` now hand back the slot, hashbrown's `Bucket`; the entry,
`get`, `get_mut` and `insert` of `map.rs` read and write through it, and
`remove` works the index out of it (`index_of`, hashbrown's
`to_base_index`). `--bounds`: 24 indexes, 23 proved (as before); 207
operations, 190 proved (200 and 184 before; the one more left is
`index_of`'s division by the slot's size, an `if` value). `--asserts`: 228 of
228.

| Workload | hashbrown | table, index (224cfaf1) | table, bucket |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,361,538 | 150,700,012 (+0.9 %) | 149,801,121 (+0.3 %) |
| `std_map.nika` churn | 16,173,401 | 16,679,665 (+3.1 %) | 16,886,608 (+4.4 %) |
| `std_map.nika` brc | 296,544,429 | 312,667,081 (+5.4 %) | 309,246,991 (+4.3 %) |
| `examples/1brc.nika` | 149,467,996 | 155,241,163 (+3.8 %) | 153,410,204 (+2.6 %) |
| `benches/brc/naive.nika` | 370,130,488 | 394,063,873 (+6.5 %) | 416,038,019 (+12.4 %) |
| game k-nucleotide | 391,104,099 | 399,050,671 (+2.0 %) | 399,050,603 (+2.0 %) |
| game binary-trees 16 | 931,658,879 | 931,658,811 | 931,658,815 |

naive is past the 5 % line, now further than before, so `map.rs` stays on
hashbrown. Its loop calls `memcmp` once a row again (10.1 M,
`CharSearcher::next_match` of `str::lines()`, as before the growth went out
of line), and `__nikaia_main`'s closure counts 251.3 M against the index
table's 239.3 M (hashbrown's build inlines it into `block_on`, 215.4 M). The
cause is the entry's pointer: naive built with only the entry on the index
again (`find` by index, `OccupiedEntry` holding it, the rest on the bucket)
counts 394,974,140, the index table's figure; holding the bucket as a `*mut`
in place of a `NonNull` (no niche in the `Entry` enum) changes nothing,
416,037,309. Suspected, not traced per instruction: the bucket held from
`find` to `and_modify` is one more value live across naive's loop, which
then keeps `lines()`' state on the stack, so the searcher's needle length is
no longer a constant (the check: the loop's `rsp` loads in both binaries).

## The entry back on the index (2026-12-15, on 53be7bce, #3754)

`find` and `find_or_insert` of `runtime/table.nika` still hand back the slot;
the entry holds the bucket's index again: `HashMap::entry` calls the new
`find_index` (the probe of `find`, answering the index), and a vacant entry's
`insert_entry` turns `insert`'s slot into its index with `index_of`, now
`pub`. `switch.patch` holds the change. `--bounds`: 25 indexes, 24 proved;
212 operations, 195 proved. `--asserts`: 230 of 230. Counted with
`measure.nika` (method as the section before), the outputs the same, byte
for byte:

| Workload | hashbrown | table, bucket (53be7bce) | table, entry on the index |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,361,536 | 149,801,121 (+0.3 %) | 154,775,463 (+3.6 %) |
| `std_map.nika` churn | 16,173,401 | 16,886,608 (+4.4 %) | 16,903,347 (+4.5 %) |
| `std_map.nika` brc | 296,544,429 | 309,246,991 (+4.3 %) | 309,032,466 (+4.2 %) |
| `examples/1brc.nika` | 149,474,986 | 153,410,204 (+2.6 %) | 154,551,834 (+3.4 %) |
| `benches/brc/naive.nika` | 370,130,488 | 416,038,019 (+12.4 %) | 394,974,859 (+6.7 %) |
| game k-nucleotide | 391,104,099 | 399,050,603 (+2.0 %) | 390,583,073 (0.0 %) |
| game binary-trees 16 | 931,658,877 | 931,658,815 | 931,658,811 |

naive is still past the 5 % line, so `map.rs` stays on hashbrown.

**Where naive's 24.8 M go** (both builds with `debug =
"line-tables-only"`, callgrind `--dump-instr=yes`, per instruction of the
loop): all of it is in the program's main closure (240.2 M against 215.4 M;
hashbrown's build inlines the closure into `block_on`, the table's does not).
Conditional branches are the same, so it is straight-line work, about 25
instructions a row:

* about 10 are stack traffic (21.8 against 11.6 a row): the rest of the
  text `lines()` walks (`[rsp+0x40]`, read four times a row, where
  hashbrown's build keeps it in `r14`), the key's length (`[rsp]`, spilled
  in the reading's digit loop and compared from memory in `same_text`),
  `[rsp+0x48]` and `[rsp+0x130]` stored and reloaded once a row;
* about 6 work the found bucket's address out of the index again (`not`,
  `lea`, `add`, `lea`, `add`) and reload a constant whose register the index
  took (`movabs r13, 0xfefe...`); hashbrown's `and_modify` writes through
  the `Bucket` pointer `find` left in a register;
* about 4 are `same_text`'s `n < 8`, which hashbrown's build folds away
  (the query's length is known to be 8 or more there, and `n == len`), and
  the table's build merges into the `n != len` branch;
* the rest spread over `str/mod.rs`, `str/iter.rs` and `pattern.rs` (+3.0,
  +2.6, +1.0 M), the same register pressure around `lines()`.

Ruled out, each a build of naive against the switched copy: the equality
handed to `find_index` by value, as hashbrown's `find` takes it, not `&mut`
(396,541,687, worse); the entry holding the slot made from `find_index`'s
index after the probe, as hashbrown's `find` makes its `Bucket`
(394,060,041, 0.9 M better). Why the table's loop holds more values than
hashbrown's, and why the closure is not inlined into `block_on`, is not
traced.

## The vacant insert out of line, the short compare on the query's length (2026-12-15, on 482b5d0e, #3754)

**Why naive's closure was not inlined into `block_on`**: its size. Built
with `find_index` out of line (`inline(never)`), the closure is inlined
again (202.9 M in `block_on`, 414.8 M in all, the calls costing more than
they save). What grew it was the table's `insert`, `inline(always)`, which
a vacant entry's `insert_entry` inlined into the loop around
`entry(k).and_modify(..).or_insert(..)` with its whole second probe
(`insert_index`, `insert_at`, `index_of`), though it runs only once a
station. `MapTable::insert` is now `@inline(never)`.

**`same_text`'s `n < 8`** (and `n < 4`, `n < 1`) is `len < 8`: the same
value once `n == len`, and the prover takes it (the reads stay proved), but
the query's length does not change within a probe, so LLVM folds it where
the class says `len >= 8` and leaves the loop where it does not.

**The entry holding the slot** as well as the index (made from the index
after the probe): 0.07 M on top of the two above, not applied. Made inside
each class's arm of `with_key!`, where the compare's address is at hand, it
brings back the per-row `memcmp` of `str::lines()` (404,989,235).

naive, each on its own (`measure.nika`'s method, the switched `std`):

| Change | naive | against hashbrown (370,130,479) |
| :--- | ---: | ---: |
| none (619fe498) | 394,974,851 | +6.7 % |
| `len < 8` | 391,618,258 | +5.8 % |
| vacant insert out of line (in `map.rs`) | 386,414,895 | +4.4 % |
| both, `insert_entry` out of line in `map.rs` | 381,803,510 | +3.2 % |
| both, `MapTable::insert` out of line (applied) | 383,856,312 | +3.7 % |
| both and the entry holding the slot | 381,727,161 | +3.1 % |

The out-of-line call is the table's, not `map.rs`'s, though `map.rs`'s
counts 2 M less: what is out of line is the table's decision, and
`map.rs` holds none (ADR-platform-layer-v1).

All seven, with both changes (`nikaia run benches/map/measure.nika`; the
`len < 8` is in both `std`s, since `same_text` serves hashbrown's map too):

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,361,538 | 150,885,621 | +1.0 % |
| `std_map.nika` churn | 16,175,864 | 16,742,884 | +3.5 % |
| `std_map.nika` brc | 294,817,264 | 302,046,292 | +2.5 % |
| `examples/1brc.nika` | 149,499,940 | 154,498,600 | +3.3 % |
| `benches/brc/naive.nika` | 370,130,479 | 383,854,213 | +3.7 % |
| game k-nucleotide | 391,104,113 | 403,852,263 | +3.3 % |
| game binary-trees 16 | 931,658,874 | 931,658,819 | 0.0 % |

No workload is more than 5 % slower, so `map.rs` goes onto the table
(next section). k-nucleotide, even before, is now +3.3 %: it inserts a new
key often, and each insert is a call. `--bounds` of `runtime/table.nika`:
25 indexes, 24 proved (the reference: 15 of 21); 212 operations, 195
proved. `--asserts`: 230 of 230.

## std's map is the Nikaia table (2026-12-15, #3754)

`map.rs` holds `runtime::MapTable` in place of `hashbrown`'s `HashTable`,
and `hashbrown` has left `nikaia-std`'s `Cargo.toml` (it is still in the
build through `tether`, whose `Rebase` for `hashbrown::HashMap` no Nikaia
type uses any more). The figures are the table above: no workload more
than 5 % slower than on hashbrown, the outputs the same, byte for byte, and
the map, block, budget, drain and hash programs of `tests/compiler`
unchanged, the order of iteration included.

`switch.patch` is now the switch itself, the diff from `map.rs` over
hashbrown to `map.rs` over the table: `measure.nika` reverses it to build
the hashbrown side, and `std` as the working tree has it is the table side.

## No map slower than on hashbrown: word keys done, text keys left (2026-12-15, on e3881f46, #3905)

`switch.patch` no longer reversed onto `map.rs` after "A map placed in the
block or the turn grows there" (896526e1): it is made again, from the
hashbrown `map.rs` of bfdf830b with that commit's places merged in (the
`_in` forms, `Asked` and `Grows` as markers, every place outside, since
hashbrown grows only through the allocator it keeps). The figures before
this round, on e3881f46 with the new patch (`measure.nika`'s method):

| Workload | hashbrown | Nikaia table (e3881f46) | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,364,511 | 152,685,213 | +2.2 % |
| `std_map.nika` churn | 16,178,839 | 17,021,196 | +5.2 % |
| `std_map.nika` brc | 294,800,998 | 305,704,464 | +3.7 % |
| `examples/1brc.nika` | 149,479,678 | 154,535,378 | +3.4 % |
| `benches/brc/naive.nika` | 370,131,967 | 381,069,662 | +3.0 % |
| game k-nucleotide | 391,104,616 | 405,551,953 | +3.7 % |
| game binary-trees 16 | 804,543,598 | 804,543,544 | 0.0 % |

**By function** (callgrind, self): for a word key the whole gap was the
vacant insert kept out of line. k-nucleotide's `count` was even
(350,550,680 against 350,473,230), and `MapTable::insert` counted
15,881,440 more; knuc's `insert` 16,606,387, churn's 2,562,787. With the
table's insert inlined, `VacantEntry::insert_entry` (`#[inline]`) stayed
out of line instead: 13,609,260 in knuc. For a text key the gap is in the
caller's loop (`__nikaia_main`'s closure, `accepted` of `1brc.nika`'s
fold): naive 226,317,786 against 215,403,120, 1brc 142,844,283 against
139,121,142.

**Per instruction** (`debug = "line-tables-only"`, `--dump-instr=yes`,
naive's loop): the entry held the bucket's index and worked its slot out
again after the probe had it (`not`, `lea`, `lea`, `add`, 4 instructions a
row); the rest is register allocation in the program's own loop (more
`mov`s around `lines()` and `find`, the `0xfefe..` constant held in a
register), and in the probe `movzx r8d, r8w; jmp` before the first set bit
and `jne; jmp` where hashbrown, whose `eq` is `likely`, has one `je` (1brc,
about 3 instructions a row of a key of 8 to 16 bytes).

What changed:

* **A word key's vacant insert is inlined** (`MapTable::insert_here`,
  `runtime::insert_inlined`: where the map does not read the key), and a
  vacant entry's `insert` and `insert_entry` are `#[inline(always)]`.
* **A text key's vacant insert is one call** (`vacant_insert_out` in
  `map.rs`: the growth check, the insert and the slot), not the `Asked`
  growth test and the table's call inlined into the loop.
* **The occupied entry holds its slot as the bytes from it to the control
  bytes** (`gap_of`, a number), not the bucket's index: the slot is not
  worked out again. `find_index` is gone; the entry calls `find`.

Each variant, `brc` / `1brc` / `naive` against hashbrown:

| Entry holds | Vacant insert of a text key | `std_map.nika` brc | 1brc | naive |
| :--- | :--- | ---: | ---: | ---: |
| index (word keys inlined only) | table's call, inlined test | +4.0 % | +3.4 % | +3.0 % |
| index | one call | +2.8 % | +3.3 % | +3.7 % |
| slot pointer (`NonNull`) | table's call, inlined test | +1.0 % | +2.8 % | +8.1 % |
| slot pointer (`NonNull`) | one call | +0.9 % | +2.8 % | +8.6 % |
| slot as an integer address | one call | +0.9 % | +2.8 % | +1.6 % |
| slot's distance from `end` (applied) | one call | +1.4 % | +2.8 % | +1.9 % |
| distance by `offset_from_unsigned` | one call | +1.4 % | +2.8 % | +1.9 % |

The slot held as a pointer brings naive's per-row `bcmp` back: the loop
keeps `lines()`' `CharSearcher` on the stack (`[rsp+0x80]`), so its
needle's length is read from memory and the compare is a call; held as a
number it is not. The integer address saves the `mov; sub` of the distance
but needs an exposed provenance; it is not applied. `byte_blocks::high_bits`
cutting the movemask to `u32` in place of `u16` changes no count.

All seven, as applied (`nikaia run benches/map/measure.nika`, the outputs
the same, byte for byte):

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,364,509 | 143,791,889 | -3.6 % |
| `std_map.nika` churn | 16,178,836 | 15,858,934 | -1.9 % |
| `std_map.nika` brc | 294,800,998 | 298,974,665 | +1.4 % |
| `examples/1brc.nika` | 149,487,987 | 153,709,398 | +2.8 % |
| `benches/brc/naive.nika` | 370,131,967 | 377,185,168 | +1.9 % |
| game k-nucleotide | 391,104,612 | 381,532,392 | -2.3 % |
| game binary-trees 16 | 804,543,598 | 804,543,544 | 0.0 % |

`--bounds` of `runtime/table.nika`: 24 indexes, 23 proved (the one fewer
was `find_index`'s, proved); 210 operations, 193 proved. `--asserts`: 234
of 234.

Left, the three text-key workloads: the probe's layout (`movzx; jmp`
before the first bit, the match not the fall-through: Nikaia has no
branch weight to give `eq`'s answer) and the register pressure of the
caller's loop. The next candidate is the issue's item 3, a key of up to 16
bytes kept as its words beside the slot, so a probe compares two words and
the length without loading the stored key's pointer (about 3 instructions
a row of naive's 8-to-16-byte keys).

## A text key's words beside the slot: what the compare can save at most (2026-12-15, on d1bbddd4b, #3913)

The compare of a stored text key, the issue's candidate, is not where the
text-key workloads lose to hashbrown. Counted with `measure.nika`'s method,
the table side alone changed in its copy of `std`
(`target/map-measure/table`), the hashbrown side as before:

| Table side's compare of a key of up to 16 bytes | `std_map.nika` brc | 1brc | naive |
| :--- | ---: | ---: | ---: |
| hashbrown (`same_text`, as before) | 294,800,332 | 149,507,058 | 370,131,301 |
| `same_text`, as applied | 298,973,999 | 153,698,258 | 377,184,499 |
| the lengths only (`same_text` returns after `n != len`) | 296,670,916 | 146,389,984 | 370,943,516 |
| none (`eq` always true after the tag) | 290,764,743 | 145,331,761 | 365,282,366 |

Any compare of a stored key loads something of the slot and tests it, as
the lengths-only row does: that one load, compare and branch already counts
more than hashbrown on brc (+0.6 %) and naive (+0.2 %). A key's words and
length beside the slot would load the length and two words from the slot
in place of the length, the pointer and two words through it: one load less
a compared slot, about 1 M instructions of 1brc's 4.2 M gap, and none of
the register pressure (naive counts 5.7 M more with the lengths-only
compare than with none, for about one compare a row). Not built: it would
not bring brc or naive under hashbrown, and it costs every text-keyed map
24 bytes a bucket and the table a second layout.

## The text-key gap per instruction: no more values live in the probe, the row loop allocated otherwise (2026-12-15, on aed805a6c, #3915)

**`measure.nika` counted a stale `std`.** It copied `std` with the working
tree's file times (`tar -x`), so a file older than a project's last build
(one a variant measured before had changed, #3913) was not built again by
cargo, and `nikaia build`'s record of that build (`cargo-fresh`, which
compares digests) then handed the same program back: `std_map.nika` brc
counted 9994 stations of 10000 on the table side, the `std` of an `eq`
answering yes after the tag. The copy now takes the copy's times
(`tar -x -m`) and each project is made again. All seven on aed805a6c, as
applied (no change of `std` in this round):

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,363,845 | 143,791,227 | -3.6 % |
| `std_map.nika` churn | 16,178,173 | 15,858,263 | -1.9 % |
| `std_map.nika` brc | 294,800,332 | 298,973,999 | +1.4 % |
| `examples/1brc.nika` | 149,489,191 | 153,701,078 | +2.8 % |
| `benches/brc/naive.nika` | 370,131,301 | 377,184,499 | +1.9 % |
| game k-nucleotide | 391,103,950 | 381,531,726 | -2.3 % |
| game binary-trees 16 | 804,542,932 | 804,542,878 | 0.0 % |

**Where naive's 7.05 M go** (`debug = "line-tables-only"`, callgrind
`--dump-instr=yes`, the row loop: `__nikaia_main`'s closure, 222,436,390
against hashbrown's 215,403,120 inlined into `block_on`; the instructions
grouped by how often they run, so a group is a block of the loop):

* **4 a row in the row loop outside the probe** (4.0 M): four register
  moves (`mov r12,rcx` before `str::lines()`' `memchr`, core
  `str/pattern.rs:437`; `mov rsi,rcx` / `mov rcx,rsi` around the `\r`
  test, `option.rs:1162`; `mov r8,rdi` before `find(";")`,
  `search.rs:196`, and `mov rdi,r8` after it, 0.56 M), the name's pointer
  spilled (`mov [rsp+0x40],rdi`, `search.rs:196`), the `memchr` pointer loaded each
  row (`mov rbp,[rip+..]`, the call then `call rbp`), and the entry's
  distance worked out of the slot again (`sub rdx,rbp`, `map.rs:620`
  `gap_of`, after `lea rdx,[rdx*8]; add rdx,rbp` made the slot,
  `lowered/table.rs:236`, `table.nika:304`): 7. Hashbrown's loop pays 3
  the table's does not: the text's end loaded from `[rsp+0x80]`, the
  `0xfefe..` constant (`movabs`) and `mov r13,-0x120`. The
  table's loop keeps the end in `r14` and the constant in `r13`, and the
  values it then has no register for move or spill.
* **About 3 a compared key in the probe** (WORDS 0.58 M rows, HALVES
  0.33 M; 2.3 M less hashbrown's own `mov r12,rbx` and the like, 1.5 M):
  `movzx r9d,dx; jmp` before the first set bit (`byte-blocks` `high_bits`
  → `simd.rs:716` `bits()`, `table.nika:302` `positions()`), the loop
  entered past its latch; the match's `jne; jmp` where hashbrown has one
  `je` (`lowered/table.rs:237`, `table.nika:305` `if eq(bucket[0])`); and
  the `add` of the slot above.

The probe loop itself holds the same values on both sides: the query's
length (`r15`), its two words (`rcx`, `rsi`), the control bytes (`rbp`),
the mask (`rax`), the tag vector (`xmm0`); the compare is `cmp
[slot+8],len; jne; mov ptr,[slot]; cmp [ptr],first; jne; cmp
[ptr+len-8],last` on both. 1brc's 4.2 M (`accepted`, 142,844,283 against
139,121,142) are the same kinds: `movzx; jmp` 1.8 M, the match's `jmp`
0.9 M, one more instruction a row in the fold 1.0 M.

**Tried, each in a copy of the table side's `std`, the three text-key
workloads** (line tables; the table side as applied counts brc
298,973,486, 1brc 153,662,791, naive 377,184,500 so built):

| Change | `std_map.nika` brc | 1brc | naive |
| :--- | ---: | ---: | ---: |
| `eq` and the empty test `likely` (hashbrown's `#[cold]` call, in the lowered `find`) | | 158,755,902 | 374,617,263 |
| `find` handing back the slot's distance, not the slot (no `gap_of`) | 299,972,555 | 158,441,663 | 382,848,663 |
| a key of more than 16 bytes searched out of line in `entry` (`inline(never)`) | 309,001,109 | 154,790,594 | 376,131,394 |
| `SetBits::next` by `NonZeroU64`, as hashbrown's `BitMaskIter` | 299,397,154 | 153,676,359 | 377,182,235 |

None brings the three under hashbrown, and each moves the row loop's
register allocation, by a different amount and sign per workload: the
branch weight alone (first row) takes naive 2.6 M down and 1brc 5.1 M up,
its probe shorter (the `movzx` gone in the WORDS class) and the fold three
instructions a row longer. So the gap is not only what the branch weight
of "A branch weight" (#3912) would move, and no value the compare holds
across the probe loop is left to take out: what is left is how LLVM
allocates the registers of the whole row loop, the program's text walk
included.

## The table's branch weights (2026-12-16, on 9dfdf2bd2, #3920)

`@likely` and `@unlikely` (ADR-370 D3) written in `table.nika` at each site
where hashbrown's probe writes `likely` or `unlikely`, each weight alone
lowered and counted with `measure.nika` (Nikaia table column; the hashbrown
column as in the first row):

| Workload | hashbrown | none | all seven | A | C | F | G | A + F |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,363,782 | 143,791,167 | 153,500,995 | 143,800,413 | 147,201,154 | 143,491,522 | 154,259,397 | 143,500,768 |
| `std_map.nika` churn | 16,178,109 | 15,858,212 | 16,531,603 | 15,728,155 | 15,811,540 | 15,811,514 | 16,668,538 | 15,681,457 |
| `std_map.nika` brc | 294,800,276 | 298,973,948 | 299,409,737 | 301,841,823 | 301,465,716 | 298,935,318 | 299,074,002 | 301,803,193 |
| `examples/1brc.nika` | 149,484,620 | 153,672,239 | 158,860,576 | 154,950,999 | 156,341,385 | 153,668,020 | 153,783,638 | 154,943,116 |
| `benches/brc/naive.nika` | 370,131,240 | 377,184,432 | 370,406,902 | 368,972,596 | 379,213,372 | 377,184,022 | 375,934,128 | 368,972,186 |
| game k-nucleotide | 391,103,900 | 381,531,677 | 399,057,283 | 381,556,786 | 398,491,811 | 381,249,176 | 399,523,914 | 381,272,000 |
| game binary-trees 16 | 804,542,886 | 804,542,829 | 804,542,829 | 804,542,829 | 804,542,829 | 804,542,829 | 804,542,829 | 804,542,829 |

The sites: **A** `find`'s key compare `@likely(eq(bucket[0]))`; **B** the
same in `find_or_insert`; **C** `find`'s empty test `@likely(group...any())`;
**D** `find_or_insert`'s `@likely(insert < 0)`; **E** its empty test after
`insert >= 0 &&`; **F** `insert_index`'s `@likely(bit != null)`; **G**
`fixed`'s `@unlikely(ctrl[index] < 0x80)`. B, D and E alone count the
column *none* within 5 instructions in every workload but 1brc, which
moves by up to 15,000 (1brc's table side varies that much from run to run,
its hashbrown column by up to 50,000), so they are left out of the table
above.

**The table keeps F alone**: it lowers knuc (-300 k), churn (-47 k), brc
(-39 k) and k-nucleotide (-282 k), and leaves naive, 1brc and binary-trees
where they were. C and G raise nearly every workload (rustc moves the
rare side out of line and the loop's registers with it), as does all seven
together. A, hashbrown's `likely(eq)` of #3912, turns naive's
`jne; jmp` into the fall-through and brings it under hashbrown
(368,972,596 against 370,131,240, -8.2 M on the table without it), but
raises `std_map.nika` brc by 2.87 M and 1brc by 1.28 M; it lowers the
seven's sum by 4.1 M, not each count, so it is not kept.

## hashbrown's probe written whole, and why naive then loses its line search (2026-12-16, on 6c63769e7, #3915)

The earlier rounds changed one thing at a time. This one wrote the table
side's `find` as hashbrown's `find_inner` is, all at once, and the entry
as hashbrown's holds its slot, and counted the three text-key workloads
(the table side's `std` changed in a copy, built and counted as
`measure.nika` does; the outputs the same, byte for byte):

* **A**: `@likely` on the key compare, `eq(bucket[0])` (#3920's A).
* **C**: `@likely` on the empty test, `group.eq(0xFF).any()` (#3920's C).
* **P16**: the matches walked as hashbrown's `BitMaskIter` walks a
  `u16`, `NonZeroU16::trailing_zeros` (`simd.rs`'s `SetBits` walks a
  `u64`: the `movzx; jmp` before the first bit).
* **R**: `find` hands back the bucket's index and the slot is made after
  the loop, as hashbrown's `find` does.
* **Entry**: what the occupied entry holds: the slot's distance from
  `end` (applied), the slot pointer (`NonNull`, a raw `*mut`, or the end
  of the element as hashbrown's `Bucket`), the address as an integer
  (`with_addr` on `end`, no exposed provenance), or the distance turned
  into the pointer once when the entry is made.

| Table side | `std_map.nika` brc | 1brc | naive |
| :--- | ---: | ---: | ---: |
| hashbrown | 294,799,590 | 149,484,953 | 370,130,537 |
| as applied | 298,934,399 | 153,665,150 | 377,183,416 |
| A | 301,802,276 | 154,998,163 | 368,971,549 |
| A inside the closures of `with_key!` (short keys, or long keys) | 298,934,401 | 153,655,141 | 377,181,112 |
| P16 | 302,076,631 | 151,784,447 | 375,275,637 |
| A + P16 | 300,400,633 | 150,940,397 | 373,012,945 |
| A + C + P16 | 300,309,997 | 150,731,337 | 370,782,309 |
| A + C + P16 + R | 300,309,997 | 150,699,708 | 370,780,041 |
| slot pointer | 297,529,507 | 153,675,216 | 402,014,192 |
| A + slot pointer | 300,810,415 | 152,829,489 | 397,382,017 |
| P16 + slot pointer | 299,761,365 | 151,773,356 | 400,106,454 |
| A + C + P16 + slot pointer (raw or end of element alike) | 295,208,270 | 150,437,061 | 393,393,636 |
| the same, the entry made in each key class's arm | 295,208,270 | 150,431,322 | 394,368,217 |
| integer address | 299,924,394 | 153,661,016 | 377,183,381 |
| A + P16 + integer address | 301,390,626 | 150,928,665 | 373,012,936 |
| A + C + P16 + distance made a pointer at the entry | 300,309,997 | 150,715,509 | 370,782,314 |

So hashbrown's probe, written whole, comes within 0.65 M of hashbrown's
naive and 1.25 M of its 1brc, and the slot pointer brings brc within
0.41 M: on `std_map.nika` brc the gap is the entry, not the probe
(`and_modify` stores through the slot pointer the probe handed out; with
the distance the loop keeps `end` and the distance live and works the
slot out again, `sub; [end + distance + field]`, and spills the random
state and the reading each row). No single row brings all three under
hashbrown, and the pointer costs naive 23 M.

**Why the slot pointer costs naive 23 M** (LLVM's own record:
`-Cremark=gvn -Zremark-dir`, and the closure's IR printed before GVN,
on `naive.nika`'s generated Rust built with cargo directly): the stores
of `and_modify` (`s.sum`, `s.count`) clobber the loads of `lines()`'
`CharSearcher` (`core/src/str/iter.rs:646`, `:680`) in GVN, so the
needle's length (1) is loaded from the stack every row, `bcmp` is called
on the needle (`memcmp` 10.1 M) and the search is not a `memchr` alone.
The searcher's stack slot is never captured (its uses are loads,
stores and `bcmp`, which captures nothing); the stores' pointer is a
`phi` of ten inputs, the slot of each key class's `find` (a GEP of the
table's loaded `end`) and `null`. With the distance, that pointer is one
GEP of `end` after the merge, and GVN forwards the needle. Building the
entry in each class's arm (as the hashbrown side does) does not help
(394 M). The hashbrown side's own `Bucket` pointer does not hit it.

Left for the issue: the slot pointer, with A, C and P16, counts brc and
1brc 0.41 M and 0.95 M over hashbrown (1brc: 0.49 M in the fold, about
one instruction a compared key in the WORDS and HALVES classes; 0.29 M
in `vacant_insert_out`, which hashbrown's side inlines; 0.15 M more in
`reserve_rehash`), and naive 23 M over until the line search survives
it. Nothing here is applied: no row lowers all three, and none was
counted on the word-key workloads.

## std's own line search, and the slot pointer applied (2026-12-16, #3949)

`t.lines()` lowers to `runtime/text_lines.nika`'s `text_lines`, whose
state is the one view of the text not handed out yet (a `find('\n')`, a
`memchr`, from the front), where Rust's `str::lines()` kept a
`CharSearcher` with a `[u8; 4]` needle in a stack slot. Counted with
`measure.nika` with ce8c3d42's compiler and with the one that lowers
`lines()` so (the same `std`), then with the occupied entry holding the slot pointer
(`map.rs`, `switch.patch` made again):

| Workload | hashbrown, `str::lines()` | table, `str::lines()` | hashbrown, std's lines | table, std's lines | table, std's lines, slot pointer |
| :--- | ---: | ---: | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,360,760 | 143,495,327 | 149,360,707 | 143,495,196 | 145,195,486 |
| `std_map.nika` churn | 16,175,036 | 15,815,299 | 16,175,112 | 15,815,258 | 15,901,854 |
| `std_map.nika` brc | 294,797,340 | 298,938,998 | 294,797,290 | 298,938,920 | 297,534,030 |
| `examples/1brc.nika` | 149,544,994 | 153,700,405 | 149,538,601 | 153,674,345 | 153,650,965 |
| `benches/brc/naive.nika` | 370,130,422 | 377,183,241 | 313,071,344 | 316,904,307 | 314,074,547 |
| game k-nucleotide | 391,105,994 | 381,248,597 | 389,697,009 | 379,844,477 | 388,311,916 |
| game binary-trees 16 | 804,551,727 | 804,551,660 | 804,551,665 | 804,551,565 | 804,551,487 |

std's line search lowers naive by 57 M on both sides (15 %) and
k-nucleotide by 1.4 M, and moves no other workload by more than 0.03 M.
With it, the slot pointer no longer costs naive its search: naive and brc
fall 2.8 M and 1.4 M, so the three text-key workloads stand 1.0 M (naive),
2.7 M (brc) and 4.2 M (1brc) over hashbrown, where the distance left them
3.8, 4.1 and 4.1 M over. The word-key workloads rise and stay under
hashbrown: k-nucleotide by 8.5 M (1.3 M under), knuc by 1.7 M (4.2 M
under), churn by 0.09 M. #3915's A, C and P16 were not applied: C alone
raised k-nucleotide 17 M and knuc 3.4 M (#3920).

## The key compare likely and a `u16` walk: six of seven under hashbrown (2026-12-16, on c618081b2, #3957)

#3915's A (`@likely` on the key compare), C (`@likely` on the empty test)
and P16 (the matches walked in a `u16`, `NonZeroU16::trailing_zeros`, as
hashbrown's `BitMaskIter`) counted on #3949's tree (std's line search, the
slot pointer), each in a copy of the table side's `std` built and counted
as `measure.nika` does, the outputs the same byte for byte. P16 is `find`'s
walk alone; *all eq* walks `find_or_insert`'s matches so too; G and H walk
every mask of at most 16 lanes in a `u16` taken from a `u64` state (G) or a
`u16` field of a struct generic over the lane count (H); K walks every mask
in a plain `u16` struct (as built, for 16 lanes and fewer):

| Table side | knuc | churn | brc | 1brc | naive | k-nucleotide |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: |
| hashbrown | 149,363,886 | 16,175,960 | 294,800,380 | 149,545,837 | 313,069,885 | 389,697,799 |
| as on #3949 | 145,189,544 | 15,895,855 | 297,528,077 | 153,723,105 | 314,075,383 | 388,312,606 |
| A | 145,203,417 | 15,770,447 | 300,813,648 | 152,852,224 | 313,088,439 | 388,337,767 |
| C | 148,604,154 | 15,853,837 | 301,421,949 | 154,532,288 | 313,269,023 | 405,272,780 |
| P16 | 145,199,706 | 15,765,719 | 299,759,876 | 151,755,673 | 312,168,061 | 388,347,852 |
| A + C | 147,198,691 | 15,765,643 | 295,683,114 | 151,523,432 | 313,211,254 | 397,087,643 |
| C + P16 | 146,904,826 | 15,723,757 | 299,644,120 | 152,607,744 | 311,445,432 | 396,815,356 |
| A + C + P16 | 145,499,317 | 15,635,629 | 295,206,773 | 150,438,046 | 312,134,054 | 388,630,208 |
| A + C + P16, all eq | 145,499,383 | 15,635,662 | 295,206,819 | 150,444,454 | 312,134,200 | 388,630,228 |
| **A + P16** | 143,504,089 | 15,640,367 | 294,393,327 | 151,905,121 | 311,928,284 | 379,880,324 |
| A + G | 151,463,701 | 16,238,645 | 302,802,782 | 155,278,646 | 315,323,272 | 406,194,481 |
| A + H | 151,463,701 | 16,238,645 | 302,802,782 | 155,286,034 | 315,323,267 | 406,194,481 |
| A + K | 144,356,046 | | | 151,921,065 | | |

**A + P16 lowers every workload** against #3949's tree and brings brc under
hashbrown; A + C + P16 brings 1brc 1.5 M lower but leaves brc 0.41 M over
and costs k-nucleotide 8.8 M. G and H keep the clear of the lowest bit
before the key compare (`lea; and; mov`, `simd.rs`'s `next`, 3
instructions a compared key: 5.1 M of the 7.1 M knuc's `main` counts
over P16) and raise every workload; a `u16` struct (K) does
not, and walking the table's `lt` masks (`reserve_rehash`) in it costs knuc
0.85 M against P16. Applied (`simd.rs`'s `positions` picks `SetBits16` or
`SetBits` by `Width<N>: Walk`, `table.nika`'s `find` writes
`@likely(eq(bucket[0]))`), with `measure.nika`:

| Workload | hashbrown | Nikaia table | |
| :--- | ---: | ---: | ---: |
| `std_map.nika` knuc | 149,363,888 | 144,351,395 | -3.3 % |
| `std_map.nika` churn | 16,175,963 | 15,648,426 | -3.2 % |
| `std_map.nika` brc | 294,800,380 | 294,433,218 | -0.1 % |
| `examples/1brc.nika` | 149,495,086 | 151,948,333 | +1.6 % |
| `benches/brc/naive.nika` | 313,069,885 | 311,928,286 | -0.4 % |
| game k-nucleotide | 389,697,799 | 380,746,600 | -2.3 % |
| game binary-trees 16 | 804,545,381 | 804,545,329 | 0.0 % |

**1brc's 2.4 M** (A + P16, `debug = "line-tables-only"`, callgrind
`--dump-instr=yes`, per instruction; 151,929,427 against 149,524,880): the
row loop (`winnow_grammar::rt::accepted`, everything inlined) 2.01 M, the
vacant insert out of line (`map.rs` `vacant_insert_out`, which hashbrown's
side inlines) 0.29 M, `merge` 0.14 M. In the row loop, by how often an
instruction runs: 6 more a row at the line search's head (`[rsp+0x118]`
copied to `[rsp+0x38]`, the rest's length stored to `[rsp+0x10]` and
loaded back twice, `mov rcx,rsi`: core `slice/mod.rs:3054`, winnow
`find.rs:92`, where hashbrown's loop keeps the length in `rbp`), the rest's
pointer stored across the probe (`mov [rsp+0x38],r15`, `hash.rs:61`) and
loaded in the fold's `max` (`bench.rs:120`, 0.96 M), against 3 fewer a row
at the end of the row (hashbrown's `[rsp+0x18]`→`[rsp+0x20]`,
`[rsp+0x118]`→`[rsp+0x50]`) and one fewer a key class's dispatch. The probe
holds the same values on both sides (`end`, `mask`, the tag vector, the
query's words); the difference is where LLVM keeps the row loop's text
cursor, not an instruction the table's source writes. With A + C + P16
the row loop is 0.49 M over (one spill of `r15` a probed group,
`[rsp+0x40]`, and its reload in the fold), and 1brc 0.93 M.
