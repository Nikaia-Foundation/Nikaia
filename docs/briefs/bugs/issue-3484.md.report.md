Result: done
Files: tests/compiler/tests/a_catch_arm_naming_parse_error_over_a_stream_walk_takes_only_it.nika tests/compiler/tests/a_catch_arm_naming_parse_error_over_a_stream_walk_takes_only_it.stdout tests/compiler/tests/a_catch_arm_naming_parse_error_over_a_stream_walk_takes_only_it.stderr
Commit: A catch arm `ParseError =>` around a @stream walk over a file takes only the grammar's error (test pins the fix from #3483)
Body: Probe (the #3465 test's `entries(...) catch { ParseError => println(f"refused: {error}"), else => println("other") }`, plus a second call on a missing file): on target/bins/374121a39420 (before 402cc823a) the missing file's io error reaches the ParseError arm ("not reached: no such file or directory") and rustc warns `Variable ParseError should have a snake case name`; on HEAD it prints "other". Fixed by 402cc823a "A pattern of the other shape is refused, and a catch arm naming ParseError takes only it" (#3483): member_of (emit_items.nika) and emit_core_pattern_written (emit_core_match.nika) took a bare name as a type only for a program-declared error (error_kind == 1), so std's module-less ParseError fell to a binding; now error_kind != 0. This commit adds only the test of the @stream shape, which failed on the old binary (prints "not reached") and passes on HEAD.
Fixes: #3484
Pushed: local 97d269e3660644f961333cb23b25a3b2879ed4e7
Tests: new test passes with `nikaia test --both-settings --project tests/compiler --filter a_catch_arm_naming_parse_error_over_a_stream_walk_takes_only_it`; on the pre-402cc823a binary it prints "not reached" instead of "other"; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none; target/nikaia-project-tests 2.0G, / 5.8G free, no new entry over 100 MB
Reviewed: 14430ec0b834fe78039e5d1af70c0c9de2c0488114423b8ad05562a0d93e7b48
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
