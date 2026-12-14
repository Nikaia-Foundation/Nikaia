Result: done
Files: crates/unsafe/task-block/src/placed.rs crates/unsafe/task-block/src/list.rs crates/unsafe/task-block/src/text.rs crates/unsafe/task-block/src/lib.rs tests/compiler/tests/list_buffer_ops.nika tests/compiler/tests/list_buffer_ops.stdout
Commit: task-block: Text and List keep their length first, in a buffer of their own
Body: New `task-block/src/placed.rs`: `PlacedVec<T>`, `#[repr(C)]` `len, ptr, cap`, allocator `Address` (no size), replaces allocator-api2's `Vec<T, Address>` in `List` and `Text`. Per-element paths (push, pop, insert, remove, swap_remove, truncate, slice deref, drop, drain, into_iter) are written there; rare ones (try_reserve, shrink, retain, dedup, resize) rebuild allocator-api2's Vec from the parts and write them back, an unwind too, so growth and freeing stay `Address`'s / `Where`'s (ADR-327 D19). Drop frees through an out-of-line `free` that tells the global free the size is not 0 (inlined, the small-texts row rose 0.6 %). New pub types `task_block::placed::{Drain, IntoIter}` for `List::drain` / `List::into_iter`. Size asserts: `List<u8>` and `Text` 24 bytes, `len` at offset 0. Rust added (task-block, unsafe runtime crate, the issue orders it): for #557 / #125. No fork or patch of allocator-api2.
Fixes: #3821
Tests: callgrind, Rust bench against task-block (opt 3, LTO, cu 1, 2,000,000 characters, Ir above an empty run), HEAD 885bfc696 -> this change: escape into &mut Text 47,889,028 -> 41,950,905 (-12.4 %); push only into &mut Text 30,136,608 -> 30,136,608; push into a local text 30,136,462 -> 30,136,448; 200,000 small texts 35,000,241 -> 34,800,227; List<u64> push 22,135,825 -> 22,135,825; std String escape 51,661,219 (reference). yaml events (benches/yaml/events, bench.nika's build settings, input bench.nika's `scalars`): 10 MB 89,109,297 (HEAD crates via NIKAIA_SYSROOT) -> 86,774,468; 1 MB 9,771,893 -> 9,534,949. task-block cargo test 30 ok, clippy --all-features -D warnings clean, Miri Stacked Borrows and Tree Borrows 30 ok. New tests/compiler/tests/list_buffer_ops (insert/remove/swap_remove/pop/extend/retain/truncate/clear/drain/owned walk on owned texts, an escape loop) ok both settings; a coverage test of the rewritten operations, not a fix test (behaviour is unchanged, no fails-before run). Program tests by filter: drain 17, swap_remove 1, retain 2, text_push 8 ok; nikaia-std --lib has no unit tests (0). Workspace clippy not run: task-block is its own workspace, linted with its own clippy.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Text and List keep their length first: `task-block`'s own `#[repr(C)]` buffer (`len`, `ptr`, `cap`) replaces allocator-api2's `Vec`, so a loop appending characters and strings to a text it was handed keeps `len` and `cap` in registers again (escape loop -12 %, yaml events on scalars -2.6 %).
Issue: complete
Friction: a filter of `nikaia test` by a common word (`list`, `text`) matches 1,478 of 3,424 program tests; there is no count before the run, so a "touched tests" run can start most of the suite unseen.
Disk freed: 75 MB of scratch builds; target/nikaia-project-tests 5.9G (cache limit 2G set for this run, no entry over 100 MB new), / 5.0G free of 252G
Reviewed: 91874c9c5374cfb3ee42e9aeb06c7b2b240161c9f93f8eb03c7ce824cb47d4d7
Pushed: local fa3d2d168f31388f7d7d82319f0424b09e31b932
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
