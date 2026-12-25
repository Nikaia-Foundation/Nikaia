Result: done
Files: benches/game/README.md
Commit: Re-count binary-trees with its boxes in main's block: 3.37x of Rust #5, malloc and free gone
Body: three local commits: (1) "Test a recursive type's boxes in main, as a task's result and over a task's budget" adds item 1's three test programs; (2) "A free beyond a block's current segment finds its segment by its address" fixes a defect in task-block met on the way: with boxes placed in main's block (8f3d6b2e, 313a5ccc) binary-trees had gone from 248.8 to 441.7 instructions a node, 70 % in `in_chain` and `give_chained`, which walked every parked segment on each free. Segments are now aligned to BLOCK (MEMORY's layout), and `Chain.numbered` maps a segment's number to its index in `parked`, updated in `next`/`swap`, `give_chained` and `Drop`; `give_if_chained` frees with one lookup. The Rust is in crates/unsafe/task-block, an allocator that cannot be Nikaia. Test a_tree_freed_in_parked_segments_finds_its_own; (3) re-count of binary-trees in benches/game/README.md, Fixes #1879
Fixes: #1879
Pushed: local c5c2c38a549ba236a2fb1384d98b6f5017b25a4c
Tests: the 4 new programs pass both settings; filters tree (16), budget (6), block (21), segment (2) pass --both-settings; task-block's own cargo test (28), clippy -D warnings, cargo +nightly miri test (28) green; pre-push green on each commit. The allocator fix changes cost, not output, so its test passes before the fix too (it guards the new lookup: a wrong index would send a free to the global allocator); fails-before not applicable to item 1's tests either, they test behaviour already built
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: binary-trees 3.37x of Rust #5 (was 5.75x): each node's box is built in the task's block, main's included, and a free in a segment beyond a block's current one finds its segment by its address instead of a walk over all parked segments (248.8 → 145.8 instructions a node with checks off, callgrind binary-trees 16, 2026-11-21, Nikaia 0.0.1517)
Issue: broke I5: Done when asks for the malloc/free share to fall but names no bound on the total, and the box placement it builds on had made binary-trees 1.8x slower (441.7 a node) until the chain lookup was fixed
Comment: #1851 binary-trees re-counted 2026-11-21 (commit "Re-count binary-trees with its boxes in main's block"): 145.8 instructions a node with checks off, 3.37x of Rust #5 (was 5.75x); malloc/free 0 % (was 71 %); the block's cut and free are now about 80 %: Boxed::at 37 %, drop 25 %, give_chained 18 %
Owner: none
Friction: game.nika -- binary-trees takes about 12 minutes per run (Rust and four Nikaia binaries under callgrind); a run of only the Nikaia rows would have cut the A/B to minutes
Disk freed: none; target/nikaia-project-tests 1.6G, / 8.2G free; new cache entries over 100 MB: rlib/df8bcfe6 668 MB, rlib/e28fde87 477 MB, rlib/af187e66 346 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
