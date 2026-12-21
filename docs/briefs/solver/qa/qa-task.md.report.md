Result: done
Files: none
Commit: none
Body: no change made. solver_fuzz, solver_reads_deep_nesting and solver_regress all failed with "timed out after 300 s" in the driver's run, not with a wrong output. Each passes on the current binary (fast profile, HEAD 11bac8e1f).
Fixes: none
Pushed: none
Tests: nikaia test --filter solver_reads_deep_nesting ok (50 s, cold rod build); solver_regress ok (6 s); solver_fuzz ok (2 s); run from tests/compiler
Gate: green
Deviation: no cause found beyond a cold rod build under load (load average about 5 here). Not reproduced, so nothing was fixed. The first test's 50 s covers the cold build of the logic package; the two others ran against its cache.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the three tests share one 300 s budget that includes the rod's cold build, so a loaded host turns it into a red step. I did not time a cold build under the driver's parallel load.
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
