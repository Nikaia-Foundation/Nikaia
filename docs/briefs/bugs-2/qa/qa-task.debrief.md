1. **Most cost:** proving `brc.nikaia` was red before the batch, with pre-batch and old-pin builds (one needed a `cargo` stub) and no binary for the record's tree. Pre-push's expectations run cost about 10 minutes.
2. **Lookups:** that CI skips the x86 perf job, that perfgate sums `summary:` and `totals:`, that the driver counts about 40 M above a hand run, and which saved binaries stand for the pre-batch tree.
3. **Checks:** perfgate, callgrind on `target/bins/`, the buffer and tether tests, clippy and pre-push were useful. The old-pin build only ruled out a cause. My first manual `cargo build` of the generated project was wasted.
4. **Brief change:** the driver should put each red perf row's figure for the pre-batch tree (`origin/develop`) into the QA input.
5. **Issue lacked:**
   - `rules-gap`: no before-batch gate result in the QA input.
   - `knowledge: CI and caches | CI's x86 perf job is skipped, so only the driver guards the x86 rows.`
6. Fact: Core | A `target/bins/<sha>/nikaia` can hold the next commit's uncommitted work (`a349a814d`'s already had `7fffe2c0f`'s cost), so check what a binary contains before bisecting with it (2026-12-22).
6. Fact: Core | Cloning a list, pushing to the copy and inserting it back into a map forces a `realloc` each time; use `map.entry(k).or_insert([]).push(v)`.
7. Fact: CI and caches | perfgate counts twice the per-process Ir (`summary:` plus `totals:`), and the driver counts `check.gate` and `check.chain` about 40 M above a hand run (2026-12-22, `4f3d5ee93`, 11c27d930).
7. Fact: CI and caches | `check.chain` x86 by hand: 1127.97 M at `11c27d930`, 1108.73 M at `61ab79c44`, baseline 1148.58 M (2026-12-22).
7. Fact: CI and caches | `brc.nikaia` x86 by hand: 32.88 M at `61ab79c44` against 32.24 M recorded; a pre-batch build and the old winnow pin do not reproduce the record (2026-12-22).
7. Fact: CI and caches | To count one row on an older tree, `git archive <sha> crates Cargo.toml Cargo.lock` into the scratchpad, build a copy of `target/perfgate/brc` with `NIKAIA_SYSROOT=<copy>/crates`, and run callgrind on the binary (2026-12-22).
