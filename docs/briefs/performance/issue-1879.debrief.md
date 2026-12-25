1. **What cost the most:** time, not turns. Each `game.nika -- binary-trees` run took about 12 minutes (Rust plus four Nikaia binaries under callgrind), and I ran it twice. I also started a stray polling loop by mistake; it was killed and was never needed.
2. **What I had to look up:** where the block allocator lives (`crates/unsafe/task-block/src/lib.rs`: `Chain`, `in_chain`, `give_chained`), how `game.nika` builds its binaries (`nikaia build --cpu=` in `target/game-bench/<name>`), and the `.sharing` test convention. The issue named none of these.
3. **Checks:** the four new programs with `--both-settings`; the filters tree/budget/block/segment; task-block's own `cargo test`, clippy and miri; pre-push; two full game runs; a callgrind A/B at depth 14. Nothing was wasted except the poller. The first full run was needed: it showed the slowdown.
4. **One change:** builder.md could say that a re-count can be A/B'd at a smaller depth by rebuilding only the Nikaia binary in `target/game-bench/<name>` and running callgrind by hand, with one full `game.nika` run at the end.
5. **What the issue lacked:**
   - `broke I5`: *Done when* bounds only the malloc/free share, not the total. The placement already built had made binary-trees 1.8x slower (441.7 a node), and nothing in the issue said so.
   - `knowledge: Measuring | task-block's free outside the current segment walked every parked segment, so a task holding a large tree paid O(segments) per free.`
6. **Traps:**
   - `Fact: Measuring | A binary of game.nika is rebuilt for an A/B with "cd target/game-bench/NAME && RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64", output target/nikaia/bin/game, in minutes, where the whole game.nika run takes about 12.`
   - `Fact: Core | crates/unsafe/task-block is its own workspace: run its cargo test, clippy and "cargo +nightly miri test" inside it; the workspace's clippy does not lint it.`
7. **For the next builder here:**
   - `Fact: Measuring | binary-trees 16 on 2026-11-21 (c5c2c38a, Nikaia 0.0.1517): 145.8 instructions a node with checks off, 3.37x of Rust #5; Boxed::at 37 %, the box's drop 25 %, give_chained 18 %, malloc/free 0 %.`
   - `Fact: Measuring | The block's segments are aligned to BLOCK, and Chain.numbered maps a segment's number to its index in parked (task-block lib.rs); the cut and free per page are what is left to cut next.`
