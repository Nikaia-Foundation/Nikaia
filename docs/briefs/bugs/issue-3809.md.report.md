Result: done
Files: crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/threads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/threads.rs tests/compiler/tests/lower_std_test_block_for_takes_at_last_use.nika tests/compiler/tests/lower_std_test_block_for_takes_at_last_use.stdout tests/compiler/tests/known/lower_std_test_block_for_takes_at_last_use.nika tests/compiler/tests/known/lower_std_test_block_for_takes_at_last_use.stdout
Commit: check: a `for` in a test block `lower-std` checks in place takes the elements at the list's last use (ADR-views-v5 D34)
Body: Cause traced: `lower-std` checks a compiler file with its `test` blocks still in it, through `check_program_body` (check_program.nika), which walked the block without setting `state.flow.last_walks`, the table `check_function_fn` makes for each function body with `check_last_walks`; with it empty, `check_core_stmt` found no last use and every `for` of the block lent. A project's `test` blocks become functions before the check (modules.rs), so `nikaia test` never reached this path. It is the sibling of the fix for #2229. `check_program_body` now computes the table for the block and restores it after. threads.nika's test drops its `.drain()`, the issue's site, which HEAD's `lower-std` refused with NK1102 at 439:27. Committed first as a known defect, moved by `nikaia test --known`.
Fixes: #3809
Tests: lower_std_test_block_for_takes_at_last_use failed on $NIKAIA_OLD (`last use: exit 1`, NK1102) and passes now, both settings, with lower_std_test_block_grown_literal; `nikaia test --std` 279 passed; `lower-std` fixpoint; clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `for` in a `test` block of the compiler's own files takes the elements at the list's last use, as in a function, so handing one on needs no `.drain()` there.
Issue: wrong I7: the suspected `check_function_kept_params` is not the cause, `check_program_body` (check_program.nika) never set `flow.last_walks` for a test block; wrong I5: the path is crates/nikaia-compiler/src/threads.nika:438, the crate moved after the Found was written
Friction: `nikaia test --std --filter TEXT` matches the underscored name only (`the_worst_of`), so a test's title as written matched 0 tests
Reviewed: 94292f65590764717386317edf01abbb0e230012ad5d834bc8a1da8069bbbe5e
Pushed: local 3417c9aabb92597f55aa55eb85e8ca2c6b9b8793
Disk freed: none; target/nikaia-project-tests 3.9G, 20G free on /, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
