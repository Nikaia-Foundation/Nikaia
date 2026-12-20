Result: done
Files: tests/compiler/tests/solver_run.stdout tests/compiler/tests/solver_sample.stdout
Commit: tests: re-record solver_run and solver_sample for the lower step counts of the once-per-row-set elimination and Bland's rule
Body: the commits e9ec4b04c and cae95ee58 cut the counters (PAR-2 and step counts only fall; solved, proved, refuted unchanged); the expectations still held the old figures.
Pushed: local 10f73d7c2bfcfbf9b58da6120f871bb4bfa31109
Tests: solver_run, solver_sample blessed and pass
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: 2c6745b2896b735507b3a62f3d94aa712418d0952f526df54363efa2023a24db
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
