Result: blocked
Files: none
Commit: none
Body: Item 1 only. Measured with temporary instrumentation (env-gated eprintln in lowered/bounds_walk.rs, reverted, tree clean, fast binary rebuilt from HEAD 5004c9db8). Run: cold `check --bounds src/sv_simplex.nika` on packages/logic, 242 s wall. Returns+fields total 177 s, so halving needs 88 s saved; the upper bound of items 2-4 is about 52 s (30 %), so half cannot be reached.
Fixes:
Pushed: none
Tests: none run (no code change); measurement only, logic cold check --bounds at HEAD 5004c9db8 with the instrumented build
Gate: green
Deviation: shares are wall microseconds per walk (Instant in the instrumented build), not callgrind instructions: a callgrind run of logic cold is about 1 T Ir and takes hours; lower-std --bounds was not measured (logic alone settles the question)
Found: Returns body and length walks plus fields cannot be halved by reads at grain, wake and carry (issue #4041 item 1, logic cold, HEAD 5004c9db8, wall seconds): | part | s | reusable upper bound | ; | rules_settle in returns rounds (3728 calls, all cost in SvSimplex.new_var, rounds 1-5 per pass 7.0/3.9/8.8/2.8/1.2, two passes) | 48.9 | RC_1, RC_2 carry only: 8.0 | ; | returns body walks: new 885 = 8.4, hit 1604, misses asked 629 = 0.3, reads(+asked/rules) 476 = 10.1, rules 15 = 0.1 | 18.9 | misses whose changed keys were all unread: 110 = 0.5 | ; | length walks: new 203 = 6.7, hit 378, misses reads 115 = 6.6, other 54 = 0.5 | 13.8 | unread keys only: 30 = 0.2 | ; | changed kinds of read keys in reads misses: pending 6.9, at_least 4.1, range+pending+at_least 3.5, range+pending 0.9, rest 1.3 | (16.7) | kind grain upper bound 16.7 | ; | fields_round walks (615 over FA1/FA2/FC1 = 54.5/31.3/9.0) incl. rules 33.5 | 94.8 | reads unchanged and same rules: 322 walks = 27.6 (no walk with reads unchanged gave another output) | ; total 177 s, the bound 0.7+16.7+8+27.6 = 53 s
Needs: supervisor decision (#4041 D1a last sentence: misses come from reads that really changed and from rules_settle rounds outside a weakening chain; half of the returns and fields walks is out of reach without a carry across the collect and strengthening rounds, which D1a refuses)
Changelog:
Issue: meets I1-I13; the 50 % target rested on I7's split, which counts rules_settle (52 s) and fields (85 s) as reusable, but rules_settle cost sits in the collect and strengthening rounds 1-3 (19.7 of 23.7 s per pass) and FA1 (54.5 s) is a first walk
Owner:
Comment: #4041 Item 1 (HEAD 5004c9db8, logic cold check --bounds, wall): returns rules_settle 48.9 s (only SvSimplex.new_var, per pass rounds 7.0/3.9/8.8/2.8/1.2; units 33 and 122 have the same rounds and times, suspected the book-alone and searching passes of bp_pre_walks both running on a cold run, unchecked); returns walks 18.9 s, of which misses with only unread keys changed 0.5 s; length walks 13.8 s (0.2 s); fields 94.8 s (FA1 54.5, FA2 31.3, FC1 9.0; reusable with reads unchanged 27.6 s). Upper bound of items 2-4 is about 53 of 177 s, under half
Friction: none beyond the time of the measurement (one 4-minute cold run; callgrind not workable at about 1 T Ir)
Disk freed: scratch 490 MB to 3 MB; target/nikaia-project-tests 580M; / 39G free of 252G; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4214
