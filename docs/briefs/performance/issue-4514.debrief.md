1. **Most turns:** finding where the input loop's 15M instructions went. The profile listed only `block_on`, with `main` and the loop compiled into it. I needed an instruction-level callgrind run, my own parser and objdump to see the push loop. Then two `extend` designs failed (a `zip` with `by_ref()`, a fold with a room check) before the hand-over to std's `Vec::extend` vectorized.
2. **Looked up:** that `nikaia_std`'s `Vec` is `task_block::List` over `PlacedVec`; how `Address` allocates outside memory; that `io::read()` returns bytes; that `Bytes::find` takes one `u8` (ADR-375); how text is cut (`find`, `after`). It also took a search to find the callgrind outputs under `target/game-bench/out/`.
3. **Checks run:** `game.nika -- k-nucleotide` six times, all useful as A/B figures. Also Miri twice (the first run stopped on rustfmt), clippy, pre-push twice and the new test. Wasted: the first Miri run and the scratch `rustc --emit asm` round (useful, but it only confirmed what std's source says).
4. **Change to builder.md:** a line saying that in a std-built program, `main` and everything it calls show up as `block_on` self cost, and that `--dump-instr=yes` plus objdump of the hot addresses finds the loop. That would have saved about 8 turns.
5. **What the issue lacked:**
   - wrong I7: it put the 8-bytes-a-letter `u64` codes (step 2) behind the cost; measured, `u8` codes cost 6.9 instructions a letter more.
   - wrong I7: it counted `block_on`'s 13.0M as input reading, but about 12.5M of it was the per-letter push loop.
   - broke I7: neither cause was marked `suspected` with a check that would settle it.
   - knowledge: Measuring | `Vec` in lowered programs is `task_block::List`, whose performance lives in `crates/unsafe/task-block/src/list.rs`.
6. **Traps for the next builder:**
   - Fact: Measuring | In a game-bench profile, the program's `main` and its loops are counted as `nikaia_std::rt::exec::block_on` self cost; run callgrind with `--dump-instr=yes` and objdump the hot addresses to see which loop it is.
   - Fact: Core | `cargo check` or Miri inside `crates/unsafe/task-block` rewrites its `Cargo.lock` (about 200 lines); restore that file before committing.
   - Fact: Core | On stable Rust only std's `Vec::extend` vectorizes a trusted-length iterator; a `zip` with `by_ref()` or a fold with a room check stays scalar.
7. **For the next builder in this area:**
   - Fact: Measuring | `nikaia run benches/game/game.nika -- k-nucleotide` builds against the working tree's std and task-block in about 12 s and leaves profiles in `target/game-bench/out/bin-k-nucleotide-safe.x86-64-v3.callgrind.out`.
   - Fact: Measuring | k-nucleotide per letter of THREE, 2026-12-21: 271.5 at c8ec46536 and 263.4 at 537b40b8 (Rust #3 293.4, ratio 0.90). At 537b40b8, `count` is 314.7M of 329.3M; the input path is about 9.8M (`from_utf8` 1.11M, `TextLines` 1.77M) and the map's `memset` 4.2M.
