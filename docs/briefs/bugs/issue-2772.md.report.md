Result: done
Files: tests/compiler/tests/sort_by_key_named_fn_lent_text.nika tests/compiler/tests/sort_by_key_named_fn_lent_text.stdout
Commit: A list of String sorted by a named fn whose String parameter is lent builds, pinned by a test
Body: The Found's probe (`t.sort_by_key(klen)`, `fn klen(x: String)`) prints `b` on HEAD a20bcda22 and on the earlier binaries 05c50bf07 and 58aed88e7; fixed by "A named function whose String or Vec parameter is lent runs through a std method over a list of them" (9ad2638da, Fixes #2674), which in emit_core_args.nika emit_arg_lent_params returns code 3 for a lent String/Vec/Array parameter, so the name is wrapped as `|a| klen(a)`; that commit's test covered map/filter/any, not sort_by_key. New test pins sort_by_key and max_by_key with a String parameter and sort_by_key with a Vec[i64] parameter; lowered output shows `sort_by_key(|__nikaia_a0| klen(__nikaia_a0))`.
Fixes: #2772
Tests: sort_by_key_named_fn_lent_text green with --both-settings on $NIKAIA_OLD (HEAD a20bcda22); pre-push green; fails-before not run (no binary from before 9ad2638da; that commit's message records the NK1343 type mismatch for the bare name)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: 8499fb760911d3771b9ff97ab0f7cf27e7b9bc51bd84e8cd814a885fd5c12337
Pushed: local b6a104c32618274ab9c6d5d904f6155d071f0d0c
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
