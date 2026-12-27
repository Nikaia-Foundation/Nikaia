Result: partial
Pushed: none
Tests: none run (nothing committed); measured with instrumented lowered copies, since restored (git status of crates/ clean)
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: the D1 fact program for a rules_check walk (items 1-3) is the only exact way found; it needs the walk's asks split from its decisions in bounds_walk.nika, more than one run
Changelog: none
Issue: met I1-I13; To build (2a) assumes a carried held set is exact, and it is not: on SvSimplex the held sets go R0 98, RK0 59, RC0 98, RC1 59, FA0 32, so a carry is exact only within a weakening chain (RC_k to RC_k+1, FC rounds), about 8 s of about 47 s per unit
Friction: none
Comment: #4041 Measured 2026-12-19 at HEAD, cold `check --bounds src/sv_simplex.nika` on packages/logic, instrumented: 169 rules_holding calls, 3m57s; SvSimplex by phase RC 37.9 s, FA 34.9 s, R0 14.6 s, RK 8.7 s, FC 0.05 s. Each search starts from 981 candidates, and round 0 takes about 80 % of it (FA0: 396 walks 9.6 s of 10.9 s; RC0: 152 walks 6.9 s of 9.0 s). Each round-0 walk is given up to 632 rules: 24 of its own plus about 608 index/inner companions (#3259). Only the own rules count, but the companions cannot go unchecked: a companion that fails stops being assumed in the same walk (`rules_ordered`, bounds_rules.nika 5125), so dropping their checks would change which own rules hold
Comment: #4041 Ruled out as exact: (a) carrying held across R0, RK, RC and FA (non-monotone, above); (b) checking only a batch's own rules in rules_check (companion failures feed back within the walk). Left: (1) a fact program per body keyed by the walk key, (2) running it in the returns rounds, (2a) rules_check as a program with the given rules as ports, (3) field ports, (4) callgrind
Disk freed: scratch binaries removed; target/nikaia-project-tests 567M, / 41G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4140
Supervisor: 2026-12-19: accepted partial; the split of asks from decisions is #4140, item 2a narrowed to weakening chains; #4041 blocked on #4140.
Needs: #4140
