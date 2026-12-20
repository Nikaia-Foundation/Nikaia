Result: done
Files: tests/compiler/tests/a_locked_build_with_missing_entries_searches_nothing.nika tests/compiler/tests/a_locked_build_with_missing_entries_searches_nothing.stdout
Commit: tests: a --locked build whose book lost its entries is refused and searches nothing (ADR-270 D19, D22)
Body: The Found no longer holds on develop (753bd93d9): 5cf382667 "nikaia.proofs keeps only what the final bounds walk rests on; a check's entry is adopted" gave ProofsBook its `locked` flag (proofs_answers.nika proofs_ask_normal: `if locked || !search` counts the miss in `searched` without proofs_search; proofs_trace_adopted adopts the book-only walk under --locked, so the searching walk and its loop search never run). Probe: a project with an asserted step and a while loop, built, then one entry dropped from nikaia.proofs, `nikaia build --locked` with a fresh NIKAIA_CACHE_DIR: exit 1, "1 question has no entry that checks", 0 files in $NIKAIA_CACHE_DIR/proofs (the same book built plainly searches 9). The new test drops every entry (traces kept), and checks with NIKAIA_DUMP_QUERIES that the --locked build dumps 0 questions and is refused, while a plain build searches and a --locked build after it passes.
Fixes: #2973
Pushed: local 2acbace70bdd2e68913d197237dc74e6c7fe4210
Tests: new test passes with `nikaia test --both-settings --filter a_locked_build_with_missing_entries_searches_nothing`; fails-before not run (the fixing commit 5cf382667 predates this run, no binary from before it); pre-push adr-refs red on another agent's tests/compiler/tests/a_pausing_catch_handler_reads_the_boxed_error_in_a_pooled_task.nika:4 (ADR-threads-v2), not mine
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the Found said the book had no locked flag; proofs_answers.nika has had `ProofsBook.locked` since 5cf382667 (2026-11-30), and a --locked build with a missing entry writes no file to the prover's user cache
Friction: none
Disk freed: probe scratch removed; target/nikaia-project-tests 1.6G, 6.3G free, no new cache entry over 100 MB
Reviewed: 91b80aa38133bdcf55ebef9d0456f3f951feb14dca03064f9a8e3811ca42c480
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
