Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/bounds_loops_in_a_row_walk_once.nika tests/compiler/tests/bounds_loops_in_a_row_walk_once.stdout
Commit: bounds: a walk past loops in a row walks the statements after each loop twice only as trials, so its cost grows with the square, not 2^n
Body: Cause traced: bounding_past_loop (bounds_walk.nika) walked the statements after a loop once plain and again with the loop's settled invariant, and each walk reached the next loop's bounding_past_loop, which did the same, so N loops cost 2^N walks of the rest. Now both walks of the rest are trials (BoundsWalk.past_trial): a loop inside a trial whose invariant settles is walked past once, without the walk with its invariant, and counts in past_skipped; the two trials are compared as before (proves more), and only the one that stands is walked again in full, and only where its trial left such a walk out. Probe `fn sum(xs: Vec[i64]) -> i64 { let mut s = 0` + N x `for x in xs { if x > 0 { s += 1 } }` + `return s }`, `NIKAIA_WORK_LOG=w.log nikaia check f.nika`: walks N=4 13 -> 13, N=6 345 -> 215, N=8 1401 -> 399, N=12 22521 -> 935, N=16 -> 1695 (target/fast at b273640f4 + this change vs $NIKAIA_OLD b273640f4, 2026-12-02); `for x in xs { s += x }` stays linear (N=4 15, N=8 27, N=12 39). Growth is now quadratic, not linear as the issue asked: the "walk again only where it proves more" rule of ADR-361 D10 needs both walks of the rest, and each trial walk is linear. nikaia.proofs (91553 -> 82288 lines) is the ledger the new binary's lower-std writes: fewer questions are asked, so their entries go; it was byte-identical over two runs, and no other lowered file of std changed, so the bounds decisions over std are the same.
Fixes: #2918
Tests: new tests/compiler/tests/bounds_loops_in_a_row_walk_once (both settings) green, and FAILED on $NIKAIA_OLD (b273640f4): "12 loops walk at most 5 times what 6 walk: false"; a_check_past_three_loops_reads_each_invariant green, its --bounds output unchanged; lower-std fixpoint (second run of the new binary left lowered/ and nikaia.proofs byte-identical)
Gate: green
Deviation: the walks grow with the square of the loop count (12 loops 935 walks), not linearly as the Found expected: comparing the walk with the invariant against the one without (ADR-361 D10) needs both walks of the rest
Found: none
Needs: none
Changelog: The bounds prover walks past loops in a row in square, not exponential, work: the statements after a loop are walked with and without its invariant as trials, and only the walk that stands is walked again in full (ADR-361 D10); twelve loops with an `if` take 935 walks instead of 22521
Issue: wrong I7: the cause was bounding_past_loop walking the statements after each loop twice with each walk recursing into the next loop, not bounding_for; broke I5: the expected linear growth cites #2885, which made asks once per body, not walks linear
Friction: none
Disk freed: none; target/nikaia-project-tests 2.7G, / 9.2G free of 252G, no new cache entry over 100 MB
Reviewed: eba64de7db72ada804f804da0300c9c317618be14c5295ad4b900ecd1bb64a55
Pushed: local c29477564f7c7e063f72d5adf7f437e39ef5fe8f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-02: auto-accepted (Result/Deviation as written)
