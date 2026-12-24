Result: done
Files: scripts/perfgate.nika tests/compiler/tests/perfgate_baseline.nika tests/compiler/tests/perfgate_baseline.stdout
Commit: perfgate: a counted command sees a fixed few environment variables, not the container's
Body: The short check counted brc.nikaia at +1.24 % because glibc walks the container's about 200 environment variables as the program starts, and the lane's gate lacked develop's a3c3ec96bd that clears them. This is that commit's diff unchanged, so the queue merges it cleanly. No commit of this batch changes brc's lowering or std. Baselines untouched.
Part: #4593
Pushed: local 976d8a5f1b2e8bb8ae39b4d434522bfcf06a5db2
Tests: perfgate --only brc.nikaia,check.gate,check.chain green (+0.29, -1.10, -1.63); perfgate_baseline ok; pre-push green
Gate: green
Deviation: the fix is develop's commit applied to the lane, not new work; perfgate_baseline not run against the unfixed script
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the lane's HEAD was behind origin/develop and so lacked a gate fix already there, which made an environment effect look like a regression of the batch
Disk freed: none
Reviewed: c20203db0eb1a104b37954a42ce48b79eb2c560302ebd5a811df0e5283d88874
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
