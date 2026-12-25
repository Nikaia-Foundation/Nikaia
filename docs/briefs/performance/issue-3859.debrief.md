1. **Most time:** the compiler build and `lower-std` cycles, about 25 minutes in all. Each `game.nika -- binary-trees` count took about 2 minutes, and I ran it five times. Reading the asm of `bottom_up` was quick and found every cost.
2. **Looked up:** the field layout of `task_block::Block` and the turn and tally paths in `lib.rs`. I also had to find where the checker picks `grown_in_turn` (`check_core_stmt.nika`). That `game.nika` keeps its callgrind outputs in `target/game-bench/out/` was not in the brief either.
3. **Checks:** task-block cargo tests, about 30 `tests/compiler` filters, the fixpoint, clippy and pre-push were all useful. One wasted step: I ran my own callgrind on the binary when `game.nika`'s own `.callgrind.out` was already there; only the one with `--dump-instr` added anything. The first `probe.nika --file` call was refused because the path was outside the checkout.
4. **One change:** the brief could say "start from `target/game-bench/out/*.callgrind.out` and `objdump` the hot function; the turn's fast path is `Block::bump_quick` and `Where::quick` in `crates/unsafe/task-block/src/lib.rs`".
5. **What the issue lacked:**
   - `wrong I7`: *Today* lists the drop, `give_chained`, the per-page count and the check walk as the cost, unmarked. The check walk is at parity, and the gap was the inlined turn cut itself.
   - `knowledge: Measuring | game.nika leaves each program's callgrind output in target/game-bench/out/, so callgrind_annotate needs no second run`.
6. Traps the next builder will meet:
   - Fact: Core | A list or text placed in a loop's turn and grown in an inner loop got `place::Turn` until 0c910080, so a probe that mixes nested loops and boxes can corrupt memory on older binaries.
   - Fact: Core | `nikaia fmt` on `check_core_stmt.nika` rewrote the whole file (it was not in fmt's style), so commit that format alone first.
   - Fact: Measuring | In a function that builds boxes, a panicking bounds check left in an inlined allocator path makes LLVM spill each built value to the stack for its landing pad; read `objdump` for `mov %rax,0x8(%rsp)` after calls.
7. For the next builder in this area:
   - Fact: Measuring | binary-trees counts 48.1 Ir a node against Rust #5's 43.3 (2026-12-15, 0c910080, `nikaia run benches/game/game.nika -- binary-trees`).
   - Fact: Measuring | At `binary-trees 16` (2026-12-15, 0c910080): `bottom_up` 33.5 Ir a node vs Rust's 27.3, `check` 10.5 vs 11.1, dropping the stretch and long-lived trees 3.1.
   - Fact: Measuring | A turn cut in `task-block` reads the thread-local `CURRENT` and checks it for null (4 Ir) and adds to the block's `turn_bytes` and `turn_cuts` (3 Ir); its fast path is `Block::bump_quick` in `crates/unsafe/task-block/src/lib.rs`.
