Result: done
Files: tests/compiler/tests/a_proved_read_of_a_field_method_at_a_tail_writes_no_brackets.nika tests/compiler/tests/a_proved_read_of_a_field_method_at_a_tail_writes_no_brackets.stdout tests/compiler/tests/a_proved_read_of_a_field_method_at_a_tail_writes_no_brackets.stderr
Commit: A proved read with a field and a method read off it, at a tail, writes no brackets: a test pins it
Body: The probe of the issue passes on HEAD (4a017c147) and prints only 3. The lowered tail is now `unsafe { nikaia_std::proven::read(&v, (0) as usize) }.name.len() as i64`, with no outer brackets. The fix is commit "A proved read with a field read off it, at a tail, writes no brackets" (Part of #2346): block_headed_from in emit_out.nika stopped bracketing a proved read when a `.` follows it. Its test covers Array tuple parts only, so a new test pins the issue's Vec field, method and cast shape with an empty .stderr.
Fixes: #2021
Pushed: local 09d1ae6db70113144f4bebcf7802b31937657779
Tests: new test passes with $NIKAIA_OLD (test --both-settings --filter); the harness compares stderr: a non-empty .stderr turned the test FAILED; fails-before not run: target/bins holds no binary from before the fixing commit, and a cold build of one is not allowed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (nikaia-project-tests 560M, / 18G free, no new entry over 100 MB)
Reviewed: af46648e2ed441772abb579a74009a516b03edd2cdfed585e523211628f80614
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
