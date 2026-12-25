Result: partial
Files: tests/compiler/tests/known/grammar_members_a_wrong_value_names_what_fits.nika tests/compiler/tests/known/grammar_members_a_wrong_value_names_what_fits.stdout
Commit: A known defect: a wrong value lists the members rule's own guards as expected (#5379)
Body: The test pins what a value of the wrong type should be refused with; it fails today.
Part: #5379
Pushed: local 91711cdc00174ba9a8ce9a6455d7698ef692efcb
Tests: the program prints `i == N` entries on the unfixed compiler
Gate: green
Reviewed: eb20210ab77879e6dd40f6a21e649c1a5c4d77132bc35d25f12d7daf16732af7
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
