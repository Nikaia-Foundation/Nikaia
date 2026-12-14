Result: done
Files: tests/compiler/tests/a_field_of_a_lent_struct_into_a_mut_parameter_lowers_to_a_shared_lifetime.nika tests/compiler/tests/a_field_of_a_lent_struct_into_a_mut_parameter_lowers_to_a_shared_lifetime.stdout
Commit: Pin #2425's probe: a field of a lent struct pushed into a mut parameter lowers to one shared lifetime, no copy (ADR-views-v4 D32)
Body: the probe already printed `abc def` on develop with `fn walk<'a>(n: &'a N, out: &mut Vec<E<'a>>)` and no copy (built by aba7482c and a2b3adcf); this commit adds it as a test that lowers the program, prints walk's line, checks for no clone/to_owned/to_string, and runs it; no compiler change
Fixes: #2425
Tests: new test passes with --both-settings; fails-before not done (item 2 was already built before this run, so nothing to stash); no compiler change, so the --filter view / keep tests are unchanged
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: rules-gap: the issue still names `Needs #2478` in a comment while #2478 has no `Fixes #2478` commit; only the supervisor's 2026-11-23 note says the part left is not needed here
Owner: none
Comment: none
Friction: none
Disk freed: none; target/nikaia-project-tests absent after the run, 6.3G free on /
Reviewed: 3c75bfb79d3a19ff4fd1178dd76bf455157c450a5d90959a9dad38fe89431d64
Pushed: local 9636f76a4b55aeb328ff1656c955c880a6c86364
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
