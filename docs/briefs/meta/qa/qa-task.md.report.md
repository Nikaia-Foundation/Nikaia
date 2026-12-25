Result: done
Files: crates/nikaia/tests/it/selfhosting_defects.rs
Commit: The lowered text a task's println is checked against is the arm form
Body: 8a269bb0ba writes a failing call of a pausing function as `(match X { __nikaia_result => __nikaia_result? })`; the assertion of two_tasks_in_a_statement_take_each_its_own_handles still named `X?`. The other red test is fixed in the commit before (0831781e, emit_core_match.nika).
Pushed: local 24db242d01907165313a1dd4cbb87c4776018a41
Tests: it process_exit:: and two_tasks_in_a_statement 27 passed; tests/compiler filters supervis 6, handed 206, both settings; new test fails on e9f97815 and passes; pre-push green (expectations 1142); clippy clean
Gate: green
Deviation: full `it` not rerun, only the two failed tests and their modules' filters; 0831781e also holds one `nikaia fmt` wrap of a line HEAD had unformatted; 8a269bb0ba's walk of list literals left as it is (a closure passed as an argument counts in its function's error set already)
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (3.5G, 19G free)
Reviewed: b70139814366875404d39516558b10c101cfc8ecbfed126af4c4db6b63f74cab
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
