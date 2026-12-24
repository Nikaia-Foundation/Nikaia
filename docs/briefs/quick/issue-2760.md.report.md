Result: done
Files: none
Commit: none
Body: Nothing to build: #2760 duplicates #2751, which the commit "project_members: a package without a src/ folder is refused like an empty one, not a raw error" (2026-11-30, Fixes #2751) already fixed in `project_members_crate_root_of` (project_members.nika), together with the test tests/compiler/tests/a_dependency_without_src_is_refused.nika. Running the issue's probe on target/fast/nikaia at HEAD 62573841e prints `…/demo/src is not there, so there's nothing to build.` plus the empty-src help, with no backtrace and exit 1. The empty-src refusal is worded the same way and has no NK code either, so the "same refusal" the issue expects already holds.
Pushed: none
Tests: target/fast/nikaia test --project tests/compiler --filter a_dependency_without_src_is_refused: ok (1 passed); I ran the probe by hand on HEAD: missing src/ gives "is not there" (exit 1), empty src/ gives "has no `.nika` files" (exit 1), and neither prints a backtrace
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: the issue is a duplicate of #2751, which was closed 2026-11-30 by a commit with a test before this issue was queued; nobody checked `git log --grep` or the probe on develop before filing it
Owner: none
Comment: #2760 Duplicate of #2751: the commit "project_members: a package without a src/ folder is refused like an empty one, not a raw error" already fixed it, with the test tests/compiler/tests/a_dependency_without_src_is_refused.nika, which passes at 62573841e. Nothing left to build, so this can be closed.
Friction: none
Disk freed: target/nikaia-project-tests is absent; / has 48G free (31% used); I created no cache entries over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
Supervisor: 2026-12-21: accepted (duplicate of #2751, nothing to build; #2760 closed as a duplicate)
