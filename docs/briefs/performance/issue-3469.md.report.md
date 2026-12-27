Result: partial
Files: tests/compiler/tests/grammar_stream_items_many.nika tests/compiler/tests/grammar_stream_items_many.stdin tests/compiler/tests/grammar_stream_items_many.stdout
Commit: tests: a @stream rule over many short items keeps its pieces and order
Part: #3469
Body: Cause traced: winnow-grammar-macros codegen/stream.rs stream_fold/item_parse/each_tap wrapped every _each item in rt::stream::emitting (Emitting context, Sink from Spare, drain, recycle) even where nothing emits; fix on winnow-grammar branch claude/stream-each-no-sink 4cd5e0c (pushed, its tests, fmt and clippy green). Callgrind, opt-level 3, 5.0 MB generated input, 1,040,000 items: driver self 176,564,148 -> 101,123,837 Ir (170 -> 97 per item, -43%), total 587,904,491 -> 515,004,825, output md5 14e1123b same as sed reference.
Pushed: local d0fb8b574
Tests: grammar_stream_items_many passes at pin 9562bd0 and with the patched engine (same output; a cost fix, so it is a guard on pieces and order, not a test that fails on the unfixed engine)
Gate: green
Deviation: pin not bumped: the fix is on a winnow-grammar branch, and the pin waits for the owner to merge it into main (CLAUDE.md, winnow-grammar)
Found: none
Needs: owner merge of keywan-ghadami/winnow-grammar claude/stream-each-no-sink (4cd5e0c) into main, then a pin bump in Cargo.toml and crates/unsafe/task-block/Cargo.toml; the rest down to 1/3 is the scan_window bookkeeping per item (stream.rs 44.8M of 101M: lazy-mode snapshot of the state 1307-1309 10.4M, loop head 6.2M, reach tracking 1341-1349 ~10M, checkpoint 4.2M), which needs a redesign of the loop
Changelog: none
Issue: wrong I7: neither suspect was the main cost (the LineBreaks clone is about 5 Ir an item, string handling was not seen); the cost was the Sink and Emitting wrapper per item. The 1/3 target lies below the loop's own rollback and reach bookkeeping
Comment: #3469 Traced: every _each item ran inside rt::stream::emitting with a Sink drained and recycled even where nothing emits. Fix on winnow-grammar claude/stream-each-no-sink 4cd5e0c: driver self 176.6M -> 101.1M Ir on 1.04M items (-43%), output identical. It waits for merge and a pin bump. The rest: scan_window snapshot/reach/checkpoint, about 43 Ir an item.
Friction: commit.nika failed with "git commit failed": its fresh private index makes git rehash every tracked file, and website/1768075880760.jpg (not mine) gives a disk I/O error (cat: Input/output error at 393216 of 5112250 bytes), so git dies of SIGBUS; committed by hand through a copy of .git/index with read-tree -m HEAD (same three files, same message). Also: nikaia runs cargo from user_cache_dir/tools, so trying an engine branch needed NIKAIA_CACHE_DIR plus deleting the cargo-fresh marker
Disk freed: scratch targets removed; target/nikaia-project-tests 1.3G; / 7.6G free of 252G (81%); no new cache entry over 100 MB
Reviewed: 9d52da3467a628f4e057b2fe2e484065a716bbd3a1d2046e232bb612b9eabf38
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-14: accepted partial: the engine fix is winnow-grammar PR #84 (claude/stream-each-no-sink 4cd5e0c), the pin waits for the owner merge; the scan_window bookkeeping per item stays in #3469
