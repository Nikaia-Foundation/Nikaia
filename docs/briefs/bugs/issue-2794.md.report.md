Result: done
Files: tests/compiler/tests/async_fail_join_within_timed_out_is_caught.nika
Commit: tests: a detached task whose fallback covers its body joins within a deadline under a catch (pins #2794)
Body: The Found's probe (`let h = async(detached) fn { slow() } catch { println("fallback"); 0 }`, `h.join(within: 20.millis(), on_timeout: task::OnTimeout::Cancel) catch { 1 }`, slow sleeps 300 ms then fails(2)) prints `1` and exit 0 on HEAD ccad54f29, no `fallback` (ADR-async-v7 D17, D22). Fixed by "async: a handle's fallback takes its crash and OverBudget (task::fell)" (the fix for #2809), which also added tests/compiler/tests/async_fail_join_within_timed_out_is_caught.nika holding exactly this probe; this commit only names #2794 in its header. Cause, traced by that commit: the fallback block was emitted as `match { body } { Ok/Err }`, so the join's TimedOut had no From in the starter's channel; now run in task::fell.
Fixes: #2794
Tests: async_fail_join_within_timed_out_is_caught green --both-settings on target/fast/nikaia (HEAD ccad54f29); fails-before not run: every binary in target/bins postdates the fixing commit; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none (target/nikaia-project-tests absent; / 13G free of 252G)
Reviewed: 3300f462c582ebca96b956de70412b81958382fd9d3e8332a081baf06478687b
Pushed: local c5fa7a9f53decd5d8f745f9e2c99b69e75cc8380
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
