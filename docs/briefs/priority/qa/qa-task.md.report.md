Result: partial
Files: tests/compiler/tests/a_number_field_written_in_a_list_sheds_nothing.nika tests/compiler/tests/a_sync_tool_that_calls_a_pausing_read_is_refused.nika tests/compiler/tests/kind_test_is_written_once.nika tests/compiler/tests/kind_test_taking_ref_is_unsized.nika tests/compiler/tests/nikaia_test_warms_the_program_std.nika tests/compiler/tests/one_std_build_for_programs_with_and_without_tasks.nika
Commit: tests: six more programs write x.bytes.len() for the length of text, as the NK1383 error asks
Body: the NK1383 sweep missed .len() on text inside source strings the tests write into a scratch project (a_number_field..., a_sync_tool..., kind_test_*, nikaia_test_warms..., one_std_build...) and one direct use; each now names .bytes.len(). All six pass with --both-settings.
Pushed: local 41a08fdef359c7526d0641ae8a582bcde002c71c
Tests: the six above pass (nikaia test --both-settings --filter each). a_rejected_loop_guess_leaves_no_entry still fails, with the same output on the driver's binaries of 534820d70 and b64d445e0 (not shown to be red on origin/develop; no binary of it here).
Gate: red
Deviation: none
Found: a_rejected_loop_guess_leaves_no_entry: second `nikaia build --no-cache` of the test's 17-line search program (fn find with a binary-search while loop, NIKAIA_DUMP_QUERIES=dir) dumps 33 questions while nikaia.proofs holds 154 result lines (139 proved, 12 refuted, 3 unknown); the test expects equal; cause unknown, suspected proofs_answers.nika proofs_ask_normal/proofs_dump (answers from the trail are not dumped) or the book keeping std-instance entries; not traced; whether develop is red on it is unchecked.
Needs: none
Changelog: none
Issue: complete
Friction: no baseline binary of origin/develop to tell a red develop test from a batch regression
Reviewed: e7012d63375d9004656b1e6871dadacbb02180c077622e6ee3797774c2cc5480
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
