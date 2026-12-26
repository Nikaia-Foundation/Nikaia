Result: done
Files: tests/compiler/tests/an_iterator_moves_its_view_field_past_the_cut_it_returns.nika
Commit: The test of an iterator that moves its view field on names the commit that fixed it
Body: The probe already passes on develop: "A cut of a view field views what the field views, not the struct" (the fix for #3529, vc_field_view in view_changes.nika) fixed it, so this commit only adds a test. The issue's program prints `one` and `two`, as Part I 6.6 and ADR-views-v5 D5 say. The test runs it whole (an `impl Iterator` whose match arm returns the cut) and adds the same through a `mut` parameter, a field of a field and a cut made in a branch. The test itself is already in the driver's merge 7cfdd58501, which took in the two untracked files; this commit adds the name of the fixing commit to its header and closes the issue.
Fixes: #3953
Tests: the new test is green at both settings with HEAD's binary; warnings.nika 0. Not run against an unfixed compiler: the fix landed before this run and no binary from before it is kept. By hand also green: the field handed to a function of the program, strip_suffix with ??, the field itself, a match value, a struct literal, split, a tuple of two cuts, a chained trim.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: the driver's merge commit 7cfdd58501 (Merge origin/develop 772897d022 into the bug lane) committed this run's two untracked, unreviewed test files, so commit.nika then refused them as unchanged and no commit carried the closing line
Disk freed: none; target/nikaia-project-tests 3.6G, 8.4G free on /, no new entry over 100 MB
Reviewed: 785268f48daebd3bc8aab43b4b328ba08dc488f8ae0168692fd3e3abd143707d
Pushed: local 6e6c7637653b783e6f27357059e0bb5de00fb3ca
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
