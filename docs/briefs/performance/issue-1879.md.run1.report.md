Result: blocked
Files: none
Commit: none
Body: nothing built or committed. Probe before the first edit: `nikaia lower benches/game/binary-trees/main.nika` writes `Tree::Node(std::boxed::Box::new(bottom_up(depth - 1)), std::boxed::Box::new(bottom_up(depth - 1)))` as `bottom_up`'s return value. The fact the issue names, `check_core_place_in_block` (check_core_stmt.nika), places only a value bound by a `let` whose later uses stay in the same block. It treats `return` as an escape. So it cannot place one of binary-trees' boxes, and the Done-when measure (malloc/free share below 71 %) cannot be reached by building what the issue says. Placing a callee's result needs a placement across calls, and no ADR decides one. ADR-327 D9 says "where the compiler cannot tell, the value is built outside"; D16 only points to D9's placement.
Pushed: none
Tests: none run; nothing changed. Probes on target/fast/nikaia (built from 25f76480f's crates): bt.nika (binary-trees), l2.nika, l3.nika lowered as shown in Found
Gate: green
Deviation: none
Found: the box of a recursive type built in a function's return value cannot be placed in the task's block under ADR-327 D9/D16 as built: `fn bottom_up(depth: i64) -> Tree sync { if depth == 0 { return Tree::Leaf }; return Tree::Node(bottom_up(depth - 1), bottom_up(depth - 1)) }` lowers to `Tree::Node(std::boxed::Box::new(bottom_up(depth - 1)), ...)`. `check_core_place_in_block` (traced, check_core_stmt.nika) counts `return` as leaving the block. Placing the box needs one of: (a) a whole-program analysis of where a result goes, over the call graph (a function's result is placed only when no caller sends it, stores it into a shared value, hands it to Rust or returns it as a task's result); (b) the caller chooses the place (two emitted bodies, or a place set around the call); (c) at a hand-over, copy out of the block. No decision yet
Found: the list placement of #490 step 5 places nothing in a plain program: `fn sum() -> i64 sync { let mut w = [4, 5]; w.push(6); let mut s = 0; for x in w { s += x }; return s }` (with `fn main() throws { println(f"{sum()}") }`) lowers to `let mut w: Vec<i64> = vec![4, 5];`, and the same `let mut w = [4, 5]; w.push(6); let n = w.len()` in `main` lowers to `vec![4, 5]`. By `check_core_place_in_block`'s doc comment (a `let`, `push`, `len`, a `for` over it), both should be `nikaia_std::block::List::from_array_in([4, 5], nikaia_std::block::Place::Block)`. Cause unknown; to settle it, print `facts.placed_in_block` after checking that file, and check whether `lower` runs `check_core_place_in_block` on these blocks
Needs: supervisor decision: how a box (and a list or text) built in a function's return value gets its place: a whole-program analysis of where the result goes, the caller choosing the place, or a copy out at the hand-over (ADR-327 D9/D16 leave it open)
Changelog: none
Issue: wrong I7: "Use the same placement fact (`check_core_place_in_block`)" cannot place binary-trees' boxes: they are built in `bottom_up`'s return value, which that fact treats as escaping, so the Done-when measure needs an undecided placement across calls; broke I5: the issue never says which sites are block-placed for a function that returns a tree
Comment: #1851 binary-trees' boxes are built in `bottom_up`'s return value. The local placement fact (`check_core_place_in_block`) cannot place them, so #1879 waits for a decision on placement across calls (a whole-program analysis of where a result goes, the caller choosing the place, or a copy out at the hand-over)
Friction: none
Disk freed: none; target/nikaia-project-tests 2.1G, / 7.9G free of 252G, no new cache entries (nothing built)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #490, #2348, #2349
