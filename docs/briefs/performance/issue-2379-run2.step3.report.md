Result: done
Files: crates/unsafe/task-block/src/lib.rs
Commit: The counting allocator touches one thread-local per call, and a free ends in Classes' own
Fixes: #2379
Changelog: `Counting` counts in the thread's tally only; a block in place takes its share of what was counted when it leaves its thread or its count is read, so an allocation no longer reads the block in place (ADR-327 D9, D10).
Reviewed: a62161f6958b21be171344d0d0a977b1a10f2435024ea2480c4c25a65e48df03
Pushed: local a6e9e6cc6ce0508f4826fb136201c3423264dd44
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
