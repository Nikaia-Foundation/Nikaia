Result: blocked
Body: nothing built or committed. Before the first edit I lowered `bottom_up` and a local tree with the HEAD binary. Neither box goes in the block: `fn local() -> i64 sync { let t = Tree::Node(Tree::Leaf, Tree::Leaf); return check(t) }` lowers to `let t = Tree::Node(std::boxed::Box::new(Tree::Leaf), std::boxed::Box::new(Tree::Leaf));`, a value D9 already keeps in the block, read one function at a time. ADR-327 D16 (decided in commit ce247cd8b, #1851) gives box placement to "step 5 of #490". That step is not built: task-block (crates/unsafe/task-block/src/lib.rs) has no box type, only the one-byte `Place` that `List`/`Text` carry, and no emitter site writes a box with a place (`Box::new` in emit_core_args.nika:692 and emit_core_places.nika:729/796/831/878). D17 decides only which boxes are placed, so the issue's item 2 and its Done when (no `Box::new` in `bottom_up`, malloc/free of `bottom_up` at zero) cannot be met until the D16 box exists. List placement does work now: `let mut w = [4, 5]; w.push(6)` lowers to `List::from_array_in(..., Place::Block)`.
Tests: none run (nothing changed); probes lowered with target/fast/nikaia at HEAD 1287665f2: `nikaia lower bt.nika` (bottom_up plus local tree, both `std::boxed::Box::new`) and `nikaia lower l.nika` (the list is placed)
Gate: green
Deviation: none
Found: none
Supervisor 2026-11-20: wait settled, the D16 box is built in 0.0.1499 (#2406)
Supervisor 2026-11-20: wait settled, the D16 box is built in 0.0.1499 (#2406)
Changelog: none
Issue: broke I4: the issue rests on ADR-327 D16's block-placed box, which no commit has built (D16 hands it to step 5 of #490). The issue does not name it with `Needs #490`, and item 2 does not say the builder builds the box. Even a local `let t = Tree::Node(Tree::Leaf, Tree::Leaf)` lowers to `std::boxed::Box::new`
Owner: none
Comment: #490 #2348 (ADR-327 D17, a returned box placed across calls) waits for this issue's step 5 box: the HEAD binary lowers even a local `let t = Tree::Node(Tree::Leaf, Tree::Leaf)` to `std::boxed::Box::new`, and task-block has no box type with a place
Friction: none
Disk freed: none; target/nikaia-project-tests 2.1G, / 14G free of 252G; no cache entries created
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor 2026-11-20: wait settled, the D16 box is built in 0.0.1499 (#2406)
