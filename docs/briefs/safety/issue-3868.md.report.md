Result: done
Files: tests/compiler/tests/a_raw_pointer_taken_again_after_its_list_moved_into_the_keep_runs.nika tests/compiler/tests/a_raw_pointer_taken_again_after_its_list_moved_into_the_keep_runs.stdout tests/compiler/tests/a_raw_pointer_taken_again_after_its_list_moved_into_the_keep_runs.stderr
Commit: Raw pointers: a pointer taken again after the move into the keep runs (test)
Body: Items 1, 3 and 4 were built by "Raw pointers: NK2306 for a pointer into an ended place, fail-closed ledger for externs and unchecked memory" (on develop); item 2's refusal by "Raw pointers: a pointer used after the move into the keep the compiler inserted is refused (NK2306)" (the fix for #4282, local in queue/safety); this commit adds item 2's missing `.stdout` program: a pointer taken after the keep move reads the kept buffer and runs (prints `2 7`, `7 2 2`), with an empty `.stderr`.
Fixes: #3868
Pushed: local 78173f536569f89eb37fcd9909e5e43233f6a834
Tests: nikaia test --both-settings --filter for a_raw_pointer_taken_again_after_its_list_moved_into_the_keep_runs, a_raw_pointer_read_after_its_list_moved_into_the_keep_is_refused, a_raw_pointer_used_after_its_place_ended_is_refused, memory_nobody_checks_touches_everything_and_may_lock: 4 passed (HEAD binary $NIKAIA_OLD); new test is a passing test of built behaviour, no fails-before; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 4.6G, 37G free on /; new entries over 100 MB: rust-library-splice/cb252b09 882 MB, rust-library-user/cb252b09 922 MB, not traced to this run)
Reviewed: 5800e9296da45a36dddcdf02b94482d03d6fec17a178ece15984212969b7e2d8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
