Result: done
Files: tests/compiler/tests/a_child_handle_over_its_block_runs_its_one_line_fallback.nika tests/compiler/tests/a_child_handle_over_its_block_runs_its_one_line_fallback.stdout
Commit: tests: a child handle whose task runs over its block runs its one-line fallback (pins #2792)
Body: The Found's probe already passes on develop (2783ab04e): `async(handle, admission: Small {}) fn { fill() } catch { println(f"fallback: {error}"); 0 }` then `h.join()` prints `fallback: the task is over its memory budget` and `0`, as ADR-async-v7 D19, D22 and ADR-327 D13 say. Fixed by "async: a handle's fallback takes its crash and OverBudget (task::fell)" (the fix for #2809), which marks such handles in facts.crashing_fallbacks and runs the fallback through task::fell. The new test pins the issue's exact one-line form with a `sync` decide; async_fail_handle_over_budget_runs_its_fallback already pins the multiline form.
Fixes: #2792
Pushed: local ccad54f29706adbfb06c33566e5e3e6f9b544a24
Tests: new program a_child_handle_over_its_block_runs_its_one_line_fallback ok under --both-settings; fails-before not run: no binary in target/bins predates the fixing commit; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: scripts/probe.nika -- --file refuses an absolute scratchpad path ("not a relative path below the working directory"), so the probe had to be copied under target/
Disk freed: none (target/nikaia-project-tests absent, / 13G free, no new cache entry over 100 MB)
Reviewed: 7cb47dc5658ad63f73e6e1a7713fa2e83d2b5915cc1dc66cecb278181b8aa4f3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
