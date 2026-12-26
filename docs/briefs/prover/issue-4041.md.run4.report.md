Result: blocked
Files: none
Commit: none
Body: Nothing built. Before the first edit I ran the issue's I7 check: an env-gated timer in the lowered bounds_walk.rs and bounds_rules.rs (rebuilt without lower-std, then restored by name; the tree is clean and target/fast/nikaia is rebuilt clean). Run: `check --bounds src/sv_simplex.nika` on a copy of packages/logic, target/ removed, empty XDG_CACHE_HOME, NIKAIA_NO_CACHE=1, wall time, 2026-12-19, HEAD 689c42913. bounds_returns took 81.7 s: rules_settle (inside it rules_holding) 52.4 s over 3558 visits, the body walks (bounds_rounds_settled) 17.0 s over 2071 walks, with 1487 visits already reusing the last walk (#2464), and the length walks 11.8 s. bounds_fields took 85.4 s over 555 walks in 57 rounds. rules_holding took 96.4 s over 169 calls, 92.9 s of it in 48 calls for SvSimplex (970 or 985 candidates, 0.2 to 10.8 s each, the held set going 32, 98, 59). Its rules_check walks missed the cache 3858 times (95.0 s): 2456 keys never seen and 1402 whose callees' returns changed, against 13602 hits. With the book allowed (NIKAIA_NO_CACHE unset) the counts were the same and SvSimplex took 87.3 s, so no rule seed applied. Output was identical across the runs.
Pushed: none
Tests: none run (nothing changed); instrumented runs only, as in Body
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: the returns and fields rounds cost 167 s on packages/logic (2026-12-19, 689c42913, wall time), and more than half of it (about 88 s in all callers of rules_settle) is rules_holding's search of SvSimplex's rules, run again in every round and in each unit. The fact program of To build items 1-3 replaces only the body walks (returns 17.0 s + 11.8 s, fields about 47 s, each still walked once to build it), so it cannot meet "fall by at least half". Decide whether this issue also takes the rule checks (rules_check walks as fact programs with the given rules as input ports, or the held set carried across rounds as ADR-prover-graph-v1 D4's candidates), or lowers the target.
Changelog: none
Issue: wrong I7: the walks for returns are not walked again in every round (1487 of 3558 visits reuse the last walk, #2464); 64 % of bounds_returns (52.4 of 81.7 s) and about 40 % of bounds_fields are rules_settle -> rules_holding for SvSimplex (48 searches, 92.9 s), which the fact program as specified does not touch; broke I5: the Done-when target (half) was not checked against a split of the 71 G between body walks and rule checks
Owner: none
Comment: #4041 I7 check (2026-12-19, 689c42913, packages/logic cold, wall time): bounds_returns 81.7 s = rules_settle 52.4 s + body walks 17.0 s (2071 walks, 1487 reuses) + length walks 11.8 s; bounds_fields 85.4 s (555 walks, 57 rounds); rules_holding 96.4 s over 169 calls, 92.9 s of it for SvSimplex (48 calls, 970-985 candidates); rules_check cache: 3858 misses (2456 new keys, 1402 changed returns) against 13602 hits. A fact program for the body walks alone cannot halve these walks; the rule search has to be part of it.
Friction: none
Disk freed: scratch binaries deleted; target/nikaia-project-tests 567M; / 42G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4138
Supervisor: 2026-12-19: decided on #4138 (closed): the rule checks belong to #4041, new item 2a; the issue is ready again.
