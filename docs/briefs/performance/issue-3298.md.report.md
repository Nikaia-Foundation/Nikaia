Result: done
Files: crates/unsafe/task-block/src/classes.rs crates/unsafe/task-block/src/lib.rs crates/unsafe/task-block/README.md tests/compiler/tests/the_allocator_hands_back_what_it_was_given.nika tests/compiler/tests/the_allocator_hands_back_what_it_was_given.stdout
Commit: task-block: the program's allocator takes blocks up to 1 KiB from size classes of its own
Body: New `Classes` (crates/unsafe/task-block/src/classes.rs, ADR-218, ADR-platform-layer-v1): 24 classes 8..1024 B (steps of 8 to 64, then four per doubling), 64 KiB pages aligned to their size with a 64 B header (class, owner heap, own free list, count of blocks out, atomic list of other threads' frees), one heap per thread, left at thread end for the next thread (a late heap under a lock serves allocations after that), emptied pages go to a shared pool for any class, pages mapped 4 MiB at a time with mmap (Linux) / VirtualAlloc (Windows) / System elsewhere and under Miri, never unmapped; larger blocks and alignments past 64 stay System's. `Counting` calls `Classes` instead of `System`, counts and tally unchanged. Rust added for Self-hosting (#125): classes.rs (747 lines, an unsafe crate's allocator plus one platform call per platform).
Fixes: #3298
Tests: the_allocator_hands_back_what_it_was_given passes under --both-settings (a behaviour test, which also passes on the unfixed compiler). The existing budget and request-count tests pass unchanged (filters mem_, budget, requests_no_memory, over_its_block, copy, no_line, segment, reuses, weight, crosses, a_map_handed, lock_update: 64 programs). The task-block crate: cargo test 29 passed, clippy -D warnings clean. A scratch 8-thread stress program (cross-thread frees, every size, realloc, 16-byte alignment, heaps reused by later threads) is correct in debug and release. pre-push green. Measured 2026-12-05 on HEAD 5f184981b, fast profile, callgrind, same output in every pair, glibc -> Classes: gate 1,216,281,758 -> 944,868,909 (-22.3 %, mimalloc 970.5 M); game 728,215,462 -> 568,608,557 (-21.9 %); drive 34,325,199,493 -> 26,005,419,109 (-24.2 %); binary-trees 14 (opt 3, 1 unit, overflow checks on) 564,946,428 -> 565,017,506 (+0.01 %, its boxes are in the task block). ru_maxrss: gate 52,948 -> 53,024 kB, game 44,696 -> 44,976 kB, drive 163,012 -> 160,052 kB, binary-trees 13,024 -> 13,044 kB
Gate: green
Deviation: the free list is the current page's list per class and thread (mimalloc's layout), not one list per class spanning pages, so an emptied page can go back to a pool for any class; pages are kept for the program, never handed back to the system
Found: none
Needs: none
Changelog: Programs allocate small blocks from size classes of their own: the program's allocator (`Counting`) now takes blocks of up to 1 KiB from 64 KiB pages per size class and thread instead of glibc's malloc, so `check --bounds` of gate.nika runs 22 % fewer instructions, drive.nika 24 % fewer, at the same peak memory (#3298)
Issue: complete
Friction: binary-trees built against HEAD's std needs the workspace root (Cargo.toml, Cargo.lock) in the `git archive` copy as well as crates/ and packages/, or the build stops with "failed to find a workspace root"; docs/decision-2383-memory.md quotes 446.8 M for binary-trees 14 where today's build with overflow checks on counts 564.9 M, without saying which setting
Disk freed: 148 MB of scratch builds; target/nikaia-project-tests 1.9G, / 9.0G free, no new cache entry over 100 MB
Reviewed: 6c02a9095125e2e2491f5f22cd1014a2984b04e4804d528c4a65f8ae9238c3a7
Pushed: local 87a467d9e47c568ee6cc79d97dab73aab5b14cd5
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
