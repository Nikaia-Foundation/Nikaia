Result: done
Files: tests/compiler/tests/one_std_build_for_programs_with_and_without_tasks.nika tests/compiler/tests/one_std_build_for_programs_with_and_without_tasks.stdout
Commit: One nikaia-std build serves check, build, run and test of a program with and without tasks (ADR-threads-v3 D9)
Body: Last item of #3711 after #3753 (checked-text's rayon gone). Measured on HEAD c78ee0746 (target/fast/nikaia, nikaia build of benches/yaml/load/load.nika in a scratch project with RUSTFLAGS='-C overflow-checks=off', as bench.nika builds load.off): nm -D --undefined-only gives 80 undefined symbols, no pthread_create, sched_getaffinity, eventfd, opendir or epoll (85 with pthread_create/dlsym/sched_getaffinity at 4ea7f0c1); left are syscall (a plain rustc -O hello world imports it too) and dlsym, the first-use lookup ADR-threads-v3 D10 orders for checked-text. New test: one project checked, built, run and tested as a file reader with no task, then as a program with two tasks, through a Cargo shim counting `Compiling nikaia-std`: 1 (the decision's second test; run 2's test compared only the generated Cargo.toml lines). The nm test a_program_with_no_task_links_no_thread_start (4ea7f0c1) is the first.
Fixes: #3711
Tests: one_std_build_for_programs_with_and_without_tasks and a_program_with_no_task_links_no_thread_start pass --both-settings; the new test pins an invariant no code of this run changed (no feature set exists to make it fail), so no fails-before run; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: scratch yaml build target removed; target/nikaia-project-tests 4.8G, / 5.7G free (86% used), no new cache entry over 100 MB
Reviewed: 83c99f0e33357474e65b6614616522a834e4b70ce6e22d1cef3e74d0b2a66d4e
Pushed: local d0110abb3c027ce8c5671a2cd2ecf5930f603929
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
