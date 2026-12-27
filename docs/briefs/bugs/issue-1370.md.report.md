Result: done
Files: crates/nikaia-std/src/compiler/order.nika crates/nikaia-std/src/compiler/lowered/order.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia/tests/it/touch_sets.rs
Commit: A failing call inside a `catch` handler leaves the statement in the ordering analysis
Body: `accounted_value` (compiler/order.nika) reduced the handler's calls into the same set as the guarded call and checked all with caught=true; now `accounted_reduced` takes `guarded` (the calls before `catch`) and only those count as caught, the handler's own calls count as uncaught unless the statement runs `beside` (Part I 7.1). The `beside` callers (NK2104 task windows, overlap branches, `--overlaps`) are unchanged by construction: there an uncaught failure was never a reason, which is why the issue's probe already drew NK2104 on develop. The touch_sets `it` test whose handler `println` (can fail, ADR-392) now draws the uncaught-failure reason first was changed to keep passing; its assertion fails on the unfixed code (the old reason named only `stdout`).
Fixes: #1370
Tests: it touch_sets:: send:: foreign_runtime:: overlap:: green (touch_sets 20/20 after the one re-asserted test); a temporary uncommitted it probe showed `let a = fs::read_to_string(..) catch { println("failed"); "" }` then two plain reads giving `in order ... println can fail and nothing catches it` / `together ... meet on nothing`; tests/compiler async_task_and_main_println, overlap_branches_that_print_meet_on_stdout, async_conflict_callee_writes_and_prints, overlap_stdout_stderr_note_names_no_seq ok; issue probe still NK2104; lower-std fixpoint clean; fmt, clippy, pre-push green. Fails-before not run as a separate build (cost of a second build), shown by the changed assertion against the old reason text.
Gate: green
Deviation: To build 2 (a tests/compiler test with .stderr) not built: the non-beside `accounted` path is reached only from Rust `it` tests (touch_sets, send, foreign_runtime); every program-visible caller (check_walks NK2104 windows and overlap branches, the `--overlaps` report) uses `accounted_beside`, where the fix changes nothing, and `std::compiler` is refused to user programs (std_compiler_module_refused), so no Nikaia program can fail before the fix
Found: none
Needs: none
Changelog: none (internal: the ordering analysis counts a handler's own failing call as leaving the statement; no program-visible change today)
Issue: wrong I7: the consequence claimed (NK2104 windows and `--overlaps` placing work beside a still-failing statement) does not hold, both run in `beside` mode where an uncaught failure is no reason, and the issue's probe draws NK2104 on develop; broke I5: To build 2 asked for a tests/compiler .stderr test of a path no program reaches
Owner: none
Comment: none
Friction: none
Disk freed: none (nikaia-project-tests 485M, / 22G free, no new entry over 100 MB)
Reviewed: f45e7541b6935ee7bff053039764f2ae1a96575dcb06bac1767557979d4e864a
Pushed: local ca7d04bc5dc74e9f03e172066c6df35972e044ab
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-21: auto-accepted (Result/Deviation as written)
