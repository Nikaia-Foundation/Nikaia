Result: done
Files: crates/unsafe/task-block/src/list.rs tests/compiler/tests/list_clone_copies_each_item.nika tests/compiler/tests/list_clone_copies_each_item.stdout tests/compiler/tests/list_clone_copies_each_item.bounds
Commit: a list's clone writes each item into the room it reserved and sets the length once, so a list of numbers is copied by memcpy
Body: List::extend_from_slice (behind List::clone, clone_in and copy_owned) pushed one clone at a time, each push checking the room and storing the length, so LLVM kept an element loop with a dead growth branch where Rust's Vec::clone is a memcpy. It now writes each clone into the reserved room through a raw pointer and sets the length once, through a drop guard so a clone that panics leaves only the written items counted (std's to_vec does the same). fannkuch-redux's plain program (one perm.clone() a permutation, n = 10): 611.9 -> 515.9 instructions a permutation with checks off, against 499 for the same algorithm written in plain Rust. Test list_clone_copies_each_item guards the new unsafe path (numbers, text, structs holding text, empty, a clone changed after); it passes on the unfixed runtime too, since the change keeps behaviour.
Changelog: a clone of a list copies its items in one pass, a memcpy for numbers: a program cloning a list of 10 integers per turn counts 16 % fewer instructions (fannkuch-redux)
Part: #1614
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Pushed: local 337afa50e21b0e60fc54674059bf814e30985c3f
