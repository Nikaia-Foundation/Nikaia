Result: done
Files: crates/unsafe/task-block/README.md crates/unsafe/task-block/src/classes.rs crates/unsafe/task-block/src/lib.rs docs/specification/adr/adr-327.md tests/compiler/tests/segments_and_small_blocks_share_one_pool.nika tests/compiler/tests/segments_and_small_blocks_share_one_pool.stdout
Commit: task-block: a segment no block holds goes to the program's pool of pages, not to the system
Body: Rust added for #557 / #125: segment_taken, segment_given, pooled in classes.rs (the existing unsafe allocator crate). The pool gives nothing back to the system, as before for small blocks (ADR-327 D20 names it as the cost). The gain is in page faults and system calls, which callgrind does not count.
Fixes: none
Tests: segments_and_small_blocks_share_one_pool is a soundness test and passes before the change too; nikaia test --filter budget 7, tree 20, _turn_ 15, task_ 105, allocator 2, spawn 6, par_ 46, segment 4 passed; cargo test in task-block 30 passed; clippy -D warnings clean; pre-push green. The full suite, Miri and Kani were not run.
Gate: green
Deviation: none
Found: `let counts: Vec[i64] = xs.par_iter().map(fn(x) { work(x) }).collect()` in a `main() throws` that also prints is NK1343 (rustc: `?` couldn't convert the error to `Thrown<IoError>`), with `catch { [] }` behind it it builds; seen where work is `sync` and builds a recursive enum in a loop's turn; cause unknown, not reduced further
Needs: none
Changelog: A loop that builds a large value each turn no longer hands its memory to the system and takes it back at every turn: segments of a task's block come from the program's pool of pages and return to it (ADR-327 D20)
Issue: complete
Pushed: local c86ae57857b9acb5f75f23d1d93d524d6e7504fa
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
