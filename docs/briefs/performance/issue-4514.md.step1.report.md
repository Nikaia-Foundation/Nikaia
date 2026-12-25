Result: done
Files: crates/unsafe/task-block/src/list.rs crates/unsafe/task-block/src/placed.rs tests/compiler/tests/a_list_extend_writes_every_item_of_an_exact_and_an_open_iterator.nika tests/compiler/tests/a_list_extend_writes_every_item_of_an_exact_and_an_open_iterator.stdout
Commit: task-block: a list's extend of an iterator of exact length goes through std's Vec::extend where its memory is the global allocator's, so a mapped byte loop is one vector loop: k-nucleotide's input loop 16.6M to 5.4M instructions
Body: `impl Extend<T> for List<T>` pushed one item at a time, each `push` checking the room, so `codes.extend(line.bytes.iter().map(..))` ran scalar at 10 instructions a byte; on stable Rust only std's `Vec::extend` takes the `TrustedLen` path that vectorizes. Where the iterator's size_hint is exact and the list's memory is outside every block (`is_outside`), the new `PlacedVec::with_std` rebuilds a std `Vec` from the parts, lets it extend, and writes the parts back on return or unwind (as `with_api` does with allocator-api2's); room for the exact length is reserved first through the list's own growth, so a refusal still ends the task. Every other iterator and a list in a block go item by item as before. Miri (Stacked and Tree Borrows) green on task-block; its `(0..100).collect()` and `collect::<List<_>>()` tests reach the new path. The new test pins the items and their order for exact and filtered iterators, Copy and owned items, past the room.
Part: #4514
Reviewed: 1818808be49b1e456230dee8b3a23ec3da9ef7ba138fe8c4edda67dfc8f7afa9
Pushed: local aaa92735bbfe77dee9e6c88b1a09577c58e99091
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
