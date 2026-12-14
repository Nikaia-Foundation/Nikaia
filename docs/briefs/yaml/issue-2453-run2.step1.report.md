Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs tests/compiler/tests/an_inner_scan_from_a_named_start_keeps_its_indexes_proved.bounds tests/compiler/tests/an_inner_scan_from_a_named_start_keeps_its_indexes_proved.nika tests/compiler/tests/an_inner_scan_from_a_named_start_keeps_its_indexes_proved.stdout
Commit: bounds: a goal left open follows an equality to the loop that changes its name (#2453)
Body: Cause traced (bounds_walk.nika bounding_missed): packages/yaml `fold` starts its inner scan at `let start = i; let mut j = start`, so the facts tying `bs[j]` to the outer counter are `j >= j#4`, `j#4 == start`, `start == i`; the #2455 chain followed only snapshot names (`#`, `@`) and stopped at `start`, so the outer loop never offered `i >= 0` (trace: `loop: offered j >= j@160, j <= start, j >= start, j == i`, goal open). Fix: a name an equality fact ties is followed on too. The new test (fold's shape: scan, `''` branch with continue, scan back to `start`, run of spaces after a break) prints 6 of 6 indexes proved, was 2 of 6 on the binary before the fix. All 164 tests/compiler `.bounds` expectations unchanged; std's ledger unchanged (lower-std fixpoint).
Changelog: Bounds: an inner scan that starts at a name the outer counter was copied to (`let start = i; let mut j = start`) keeps its indexes proved (ADR-361 D2, #2453)
Part: #2453
Reviewed: 057597a6910faae0adacb3d9e5364a3d88ba80c9d9e488dfddf1f36e83f63449
Pushed: local ed4a48cfa6a90404164e025258265301f3e761b3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
