Result: done
Files: tests/compiler/tests/a_proof_only_the_new_engine_finds_is_kept_as_its_log.nika
Commit: tests: the tampered-step test changes the first l0 step whatever its id, which shifts each time std changes
Body: the id l0/129.131 was gone again (the log holds l0/1.6.4.85 today), so the tampered log still checked; the sed now appends a digit to the first l0/.. step's premises, which no log holds.
Pushed: no
Tests: a_proof_only_the_new_engine_finds_is_kept_as_its_log ok; wasm_library_exports_its_entry_points ok (step 1); target_has_answers_each_named_level_at_build_time timed out at 300 s under load in the batch, ok alone
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
