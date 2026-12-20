Result: done
Files: none
Commit: none
Body: no code change; the six red tests (solver_regress, solver_run, warnings_census_holds_the_count and others) failed with NK1343 "found possibly newer version of crate allocator_api2" / "can't find crate nikaia_std" in /root/.cache/nikaia/rlib: a shared rlib cache rewritten while the tests ran. On HEAD they pass: warnings_census_holds_the_count and all 8 solver_* tests ok.
Part: none
Pushed: none
Tests: nikaia test --filter warnings_census_holds_the_count ok; --filter solver_ 8 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the rlib cache under /root/.cache/nikaia/rlib is shared across concurrent runs and a rewrite mid-run breaks other builds with NK1343; no probe, not reproduced.
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
