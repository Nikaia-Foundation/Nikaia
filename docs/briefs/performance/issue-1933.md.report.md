Result: done
Files: crates/nikaia-std/src/compiler/check_room_ahead.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_room_ahead.rs docs/specification/10-nikaia-light.md docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_text_pushed_from_its_source_is_warned.nika tests/compiler/tests/a_text_pushed_from_its_source_is_warned.stdout tests/compiler/tests/a_text_pushed_from_its_source_is_warned.stderr tests/compiler/tests/a_text_folded_from_its_source_is_warned.nika tests/compiler/tests/a_text_folded_from_its_source_is_warned.stdout tests/compiler/tests/a_text_folded_from_its_source_is_warned.stderr tests/compiler/tests/a_text_pushed_from_elsewhere_is_not_warned.nika tests/compiler/tests/a_text_pushed_from_elsewhere_is_not_warned.stdout tests/compiler/tests/a_text_pushed_from_elsewhere_is_not_warned.stderr tests/compiler/tests/fix_writes_room_ahead.nika tests/compiler/tests/fix_writes_room_ahead.stdout
Commit: Warn with NK1385 on a String built by push from a source that bounds it
Body: New check check_room_ahead.nika (no new Rust, called from check_core_block): a `let mut out = String()`/`""` whose only later use is one loop over `s.VIEW`, `0..<LEN` or `while i < LEN` (LEN `s.len()`, `s.VIEW.len()`, or a let of either) pushing only parts of `s` (item, index, between/before/after, `.text()`) warns NK1385; its edit writes `String(capacity: s.len())`. Spec Part I sentence after *Room ahead is an option of the constructor*, NK1385 row in Part III.
Fixes: #1933
Pushed: local c4087853ce33a995df1d12ffcfba860e146045b5
Tests: the 4 new tests in tests/compiler/tests pass with target/fast/nikaia (3 and 1 warnings; the silent test has 5 cases); old binary ebbc71991 gives 0 NK1385 on both warned tests, so they fail there; of the 83 existing tests/compiler programs with a .stderr and an empty-text let, none draws NK1385; packages/yaml check: no NK1385; lower-std ran twice, the lowered output did not change on the second run (fixpoint); a scan of the compiler and std .nika files holding an empty-text let (nikaia check each, 300 s each) found no NK1385, but two files ran past 300 s and the scan was stopped at its background time limit, so not every file was checked; cargo fmt clean
Gate: green
Deviation: To build 4 not built: yaml `fold` left at `String()`. Measured 2026-11-21 at ebbc71991, load large 10 MB, checks off: sizing it moved the total from 5,044,450,663 to 5,229,461,615 (+3.7 %, malloc 145.7 M to 193.7 M, _int_free 199.0 M to 260.9 M) and left Vec<u8>::grow at 73,593,104. Its callers are Text::write_str (67.7 M) and the bench's dump (10.9 M), not fold. Every byte of output was the same.
Found: none
Needs: none
Changelog: NK1385: a warning on a String built by push from a source that bounds it | `let mut out = String()` filled in one loop over `s` (its view, `0..<s.len()` or `while i < len`) with parts of `s` now warns NK1385, and `nikaia fix` writes `String(capacity: s.len())` (ADR-149 D5).
Issue: wrong I7: the figures (6.52 G total, grow 4.17 %) are stale; today the total is 5,044 M and grow is 1.46 %, and grow comes from write_str and dump, not fold. broke I5: the forms `s.chars()` (NK1353) and `raw[i..<i+1]` (NK1214) are refused today, so the check uses views and between. By the issue's own rule `fold` is not flagged: it pushes literals and calls a helper, push_between.
Owner: none
Comment: none
Friction: none
Disk freed: 34M (target/yaml-bench-1933); target/nikaia-project-tests 1.7G, / 8.9G free of 252G, no new cache entry over 100 MB
Reviewed: 7cbc2003cb6afa883c81c6060ee955e945d087357359c40606cca64c8452a8e3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
