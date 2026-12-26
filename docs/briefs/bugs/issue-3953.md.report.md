Result: done
Files: tests/compiler/tests/an_iterator_moves_its_view_field_past_the_cut_it_returns.nika tests/compiler/tests/an_iterator_moves_its_view_field_past_the_cut_it_returns.stdout
Commit: A test pins that an iterator moves its view field on past the cut it returns
Body: The probe already passes on develop: "A cut of a view field views what the field views, not the struct" (the fix for #3529, vc_field_view in view_changes.nika) fixed it, so this commit only adds a test. The issue's program prints `one` and `two`, as Part I 6.6 and ADR-views-v5 D5 say. The test runs it whole (an `impl Iterator` whose match arm returns the cut) and adds the same through a `mut` parameter, a field of a field and a cut made in a branch.
Fixes: #3953
Tests: the new test is green at both settings with HEAD's binary; warnings.nika 0. Not run against an unfixed compiler: the fix landed before this run and no binary from before it is kept. By hand also green: the field handed to a function of the program, strip_suffix with ??, the field itself, a match value, a struct literal, split, a tuple of two cuts, a chained trim.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
