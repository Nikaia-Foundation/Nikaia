Result: done
Files: tests/compiler/tests/par_iter_runs_on_at_most_cores_threads.nika
Commit: test: the par_iter thread test writes its child program as an f-string, so it draws no NK1111
Body: The child source held `{task::cores()}` in a plain string, one NK1111 above the warning census.
Pushed: local 406f9c5bb768aafc04a4c056b5a6ee642c112790
Tests: par_iter_runs_on_at_most_cores_threads (--both-settings) 1 passed; warnings.nika on the file and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none
Reviewed: 7bf6ef7f53bfc2ee1961243a1e9e9bd3d0bc52f08708b0e7bd41143e03445b36
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvE7rnvP9L6dcuVgGV
