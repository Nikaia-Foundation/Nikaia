Result: done
Files: packages/logic/src/sv_sat.nika packages/logic/src/sv_dimacs.nika packages/logic/src/sv_rod_line.nika packages/logic/tests/a_sat_minimises_learned_clauses.nika (+.stdout, 5 re-blessed stats .stdout, package ledgers) docs/solver-research.md
Commit: 2d1262b2 logic: learned-clause minimization caches failed walks (poison), stops 1000 reasons deep, and counts its literals; aec7c73e docs: solver research records learned-clause minimization against the #4071 sample
Fixes: #4436
Pushed: local aec7c73e
Tests: a_sat_minimises_learned_clauses passes (pigeonhole 7-into-6: 10589->8122 learned literals; random 3-SAT 120/516: 5557->4274; both unsat both ways, sv_check holds), and fails on HEAD with "unknown (settings rows=0,minimize=0)"; whole logic package 128 passed after re-blessing 5 stats-line tests (only the new counters were added); pre-push green
Gate: green
Deviation: stats line says "minimized literals" (the code's spelling), not "minimised literals"; compare --sat ran our solver only (kissat and CaDiCaL not installed, §7 holds their figures): 15 solved (§7: 11), 0 wrong, PAR-2 107.2 s (§7: 110.7 s), recorded in docs/solver-research.md §7.2
Found: learned clauses are still 3.6x/2.5x/1.3x kissat's length at 30k conflicts (bitvector/9b5f767e 97.5 vs 27, hardware-verification/d672bdbc 59.7 vs 24, termination-analysis/ad9eb96b 36.3 vs 28; rod `--stats "xor:budget=30000,minimize=1" FILE`): shrinking (all-UIP per level, kissat's shrink) is the next step, ruled out of #4436, no decision yet
Needs: none
Changelog: The SAT solver's learned-clause minimization caches failed walks, stops 1000 reasons deep, and counts learned and minimized literals in its stats line
Issue: wrong I7: analyze already minimised recursively since #4075 r4 (b5c71965c); #4441's figures (236/313/88 literals per clause) are the minimize=0 run, minimize=1 gives 97.5/59.7/36.3; body says it no longer waits for #4434, the driver's comment says it does; built on the body
Owner: none
Comment: none
Friction: scripts/solver.nika run refuses xor: engines ("unknown engine"), so the minimize=0/1 figures came from the rod binary target/solver-rod/*/solver_rod --stats directly
Disk freed: /tmp/claude-4436/head removed; target/nikaia-project-tests 569M; / 36G free of 252G (49%); no new entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-21: auto-accepted (Result/Deviation as written)
