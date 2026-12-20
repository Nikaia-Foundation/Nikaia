Result: done
Files: tests/compiler/tests/a_copy_per_type_reads_a_parameter_only_in_the_arms_it_keeps.nika
Commit: The copy-per-type test reads text through `.bytes.len()`, so it draws no NK1383 warning
Body: the test's `len()` on text now warns (NK1383) and its .stderr is empty; `.bytes.len()` gives the same output.
Pushed: local 23d3c8806420e8fe313e89c1d3cbc5d334eaa0b1
Tests: nikaia test --both-settings --filter a_copy_per_type green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 1d0aef8b47b1ee2a5c4d5b911cb46e6408063895e64e6b07356f933423c9c7f1
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
