Result: done
Files: crates/nikaia-std/src/compiler/check_walked.nika crates/nikaia-std/src/compiler/sync.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_walked.rs crates/nikaia-std/src/compiler/lowered/sync.rs tests/compiler/tests/a_finding_is_said_once_per_site.nika tests/compiler/tests/a_finding_is_said_once_per_site.stderr tests/compiler/tests/a_package_calls_its_own_rust.stdout tests/compiler/tests/a_trait_method_with_a_view_result_and_no_from_is_refused.stderr
Commit: A finding is said once where it would print the same: two sites of one name in one statement gave each finding twice
Body: Cause traced: a finding's span is its whole statement, and a label underlines its word where that word first appears, so two calls of one name in one statement (`twice(twice(x))`), or two `ref String` parameters in one signature, gave findings identical character for character. check_walked_settle now drops a finding whose code, severity, span, message, notes, help and labels are all the same as an earlier one (check_walked_once_per_site). sync::unit_violations does the same for NK2202 (once_per_site). Two recorded outputs that had held the duplicates are re-blessed.
Fixes: #2247
Pushed: local 083cfe93acbb26685869686908b9e42b15dc6d94
Tests: new a_finding_is_said_once_per_site (both settings) green; on $NIKAIA_OLD it gives 4 errors (NK1117 x2, NK2202 x2) where 2 are expected; a_package_calls_its_own_rust and a_trait_method_with_a_view_result_and_no_from_is_refused re-blessed, green both settings; 11 more tests whose outputs repeat a header and location: green; lower-std fixpoint clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Each check finding is now said once: two calls of one name in one statement, or two `ref` parameters in one signature, no longer print every refusal twice (NK1117, NK1171, NK2202, NK1261).
Issue: broke I5/I7: the probe's single `words::thrice` call already passes on HEAD; the doubling needs two sites of one name in one statement (`words::thrice(words::thrice(x))`, as in a_package_calls_its_own_rust), and the issue gave no cause
Friction: none
Disk freed: 0; target/nikaia-project-tests 725M, / 12G free, no new cache entry over 100 MB
Reviewed: 5ca0b682eddeba9e4e1a28782af6c211c13137eff49fd429e508f3f4ce5713dd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
