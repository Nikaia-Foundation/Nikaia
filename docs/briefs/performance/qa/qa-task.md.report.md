Result: done
Files: scripts/perfgate.nika tests/compiler/tests/perfgate_baseline.nika tests/compiler/tests/perfgate_baseline.stdout
Commit: Perf gate: a counted command sees a fixed few environment variables, not the container's
Body: brc.nikaia was +1.14 % from this container's 200 environment variables, which the C library walks at program start: one binary counts 16,293,434 with them and 16,138,497 under `env -i` (0.96 %). No unpushed commit added the work (std of origin/develop counts no lower). This is a3c3ec96bd of queue/bugs-2, not yet on develop, applied with its three conflicts against the empty-cache and per-token changes resolved (both sides kept); a merge of that branch will meet the same conflicts. No baseline or tolerance changed.
Part: #4593
Pushed: local 10d49ea8e348dc959162a4284c465bdda6996a5b
Tests: perfgate_baseline and perfgate_trust pass; `perfgate.nika -- --only brc.nikaia,check.gate,check.chain` green (brc +0.15 %, check.gate -0.63 %, check.chain -0.75 %); fails-before is the driver's red run (brc +1.14 %); pre-push run.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The performance gate counts a command with only a fixed few environment variables, so a count no longer depends on the machine's environment
Issue: complete
Owner: none
Comment: #4593 A second cause of a differing count: the environment's size (200 variables cost brc.nikaia 0.96 %). The gate now drops all but a fixed few (a3c3ec96bd of queue/bugs-2, carried into the performance lane).
Friction: the fix already sat on queue/bugs-2 while this lane's gate was red for the same cause. The winnow-grammar pin f148143, already on develop, costs brc.nikaia 58,575 instructions (+0.36 %) against 43ff9cd (same std and program, built by hand), inside the 1 %.
Disk freed: my scratch builds; target/nikaia-project-tests 2.0G, / 7.7G free
Reviewed: df2857166e5679ddbf1329a08be3319a82065072079912ca995b3155a5cacf66
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
