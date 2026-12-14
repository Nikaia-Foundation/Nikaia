1. **Most time:** the attribution, not the fix. `callgrind_annotate` put 99.9 % of the cost in `main`, because everything is inlined. I had to write a parser for the `--dump-instr` output and sum costs by address range. My first parser got the `positions: instr line` columns wrong and skipped nothing after `calls=` lines, which cost a turn. The two full `game.nika` counts took about 2.5 minutes each and were well spent.
2. **Looked up:** how #3356 chose its path (`git show` of its commit), where `byte_blocks::lookup` lives, and how `game.nika` names its binaries and callgrind files under `target/game-bench/`. A pointer from the issue to #3356's commit subject would have saved the first.
3. **Checks run:** both `game.nika` counts, the `--dump-instr` callgrind of each program, `check`, `run` at both CPU levels, `bench_game_tsv` and pre-push. Partly wasted: building and counting my scratch byte variant by hand, since `game.nika` gave the same figure (183.6) a few minutes later.
4. **One change:** builder.md could say that game binaries inline everything, and that a per-loop table needs `--dump-instr=yes`, `objdump` and summing by address range. A ready script in `scripts/` for this would have saved the most.
5. **What the issue lacked:**
   - `broke I9`: the *Done when* clause about the newest `table.md` on `bench-history` cannot be checked by a run, and that history counts only `x86-64-v3`, which item 0 does not move.
   - `rules-gap`: "the program stays the way it was first written" survived the retarget to `speed.nika`, yet item 0 orders a change to that program.
   - `knowledge: Measuring | an issue's "five functions" table is per address range, since Nikaia and Rust game binaries inline everything into one function.`
6. **Traps:**
   - `Fact: Measuring | callgrind --dump-instr writes "positions: instr line", so the Ir is the third field, and the line after "calls=" is an inclusive call cost to skip.`
   - `Fact: Measuring | game.nika's token column reads the source when the table is printed, not when the program was built, so an edit made mid-run shows up in it.`
7. **For the next builder in this area:**
   - `Fact: Measuring | fannkuch-redux at n=10, checks off, game.nika on 2026-12-08 (0b60680ef, then 821d988f): Rust #6 81.5 a permutation; speed.nika 104.4 at x86-64-v3 (1.28x); at x86-64 927.7 (11.38x) before 821d988f and 183.6 (2.25x) after.`
   - `Fact: Measuring | fannkuch speed.nika at x86-64-v3, 2026-12-08 at 821d988f: the flip loop is 58.5 % of instructions, 10 a flip against Rust's 8, the extra two being the checked reverse[k] index.`
   - `Fact: Measuring | NIKAIA=$PWD/target/fast/nikaia target/fast/nikaia run benches/game/game.nika -- NAME takes about 2.5 min for one game and leaves its binaries and callgrind files under target/game-bench/{bin,out}.`
