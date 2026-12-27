Result: blocked
Pushed: none
Tests: A/B with one binary (draft at wip/4419-resume 046185a1e, NIKAIA_NO_RESUME=1 off vs on), cold lower-std of two copies, both runs in parallel: loop.body walks logic 20091 -> 26616 (+32 %), compiler 48079 -> 48200; panics laps (parallel, so not comparable to 15.9/24.2 s) 57.0/113.0 s -> 119.1/129.6 s; wall 286.5 -> 324.2 s; diff -rq: lowered .rs identical, nikaia.proofs differs (3519 lines gone, 2432 new); bounds/prove filters not run since the Done-when figure failed
Gate: green
Deviation: nothing committed; the draft (resume points pushed at each loop of the trial's block while past_skipped is unchanged and every loop before had trial == 1, cut where a decision phase skips, taken in bounding_past_whole) is kept only on wip/4419-resume, with the temporary counter and switch
Found: none
Needs: supervisor decision: option c of #4419 is not exact. NIKAIA_WORK_LOG per file, same binary, resume off -> on: maps.nika walks 1394 -> 1075 and prover_loops.nika 2181 -> 1870, asks unchanged (as intended); but sv_array.nika sv_array_scan walks 268 -> 384 and asks 454 -> 776, sv_xor.nika 3318 -> 4720 / 10699 -> 15094, bounds_walk.nika 8285 -> 9420 / 12363 -> 17554. Suspected cause (not traced): state that BoundsMark does not restore and the trial leaves different from the chain of re-walks: walk.entries (fresh x#N names in question texts), walk.kept, axioms/floors/unnamed, trial_settled. The check that would settle it: a --bounds-trace of sv_array_scan (6 top-level loops) with resume off and on, compared at the first differing question.
Changelog: none
Issue: the brief's exactness argument covers only BoundsMark's fields; a walk-count drop of a third cannot come with identical nikaia.proofs while question texts carry walk-order fresh names, which the brief should have settled first
Comment: #4419 Resume from a trial's snapshot (option c), measured with a cold lower-std A/B on one binary: loop-body walks rise in logic from 20091 to 26616, compiler 48079 to 48200. The lowered .rs is identical, but nikaia.proofs differs. Some files gain as meant (maps.nika 1394 -> 1075 walks, asks unchanged); others ask more (sv_array_scan asks 454 -> 776). Draft at wip/4419-resume.
Friction: none
Disk freed: /tmp/s4419 copies removed; target/nikaia-project-tests 2.2G, / 14G free (81 %), no new cache entry over 100 MB; tree back at HEAD dbd1bb9a7 (cold HEAD lower-std reproduces HEAD's nikaia.proofs byte for byte, wall 121.6 s), target/fast rebuilt at HEAD
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
Needs: #4431
