Result: done
Files: docs/solver-research.md packages/logic/tests/pseudo_boolean_colouring_builds_reason_clauses_where_analysis_needs_them.nika
Commit: solver-research: colouring files 19/19 within 10 s, PB 75/77, QF_LIA 578/581 (#4075 r4)
Body: b5c71965 enters clausal rows as cover clauses under pb=clauses (pb_covered keeps the whole-query search) and minimizes learned clauses (MiniSat recursive form; each removed literal's reason becomes a hint in trail order, which sv_check replays); b4a6e4de turns minimization off in the CDCL(T) search with partial checks (sat.minimize = pb.whole), where c_inference lost 40_40_78_15_sat and 50_50_12_14_sat.
Fixes: #4075
Tests: logic package 126/126; solver_regress --both-settings ok; pre-push green; compare --timeout 10: colouring 19/19 proved, certificates checked, slowest 6.6 s; PB 75/77 (r4-pb.txt); QF_LIA 578/581, 0 wrong, no family lost vs #4018 or #4234 (r4-qflia.txt)
Gate: green
Deviation: none; the cut came from rows as cover clauses plus minimization (70.61 G to 40.13 G Ir on 3COL almost3reg-l040), not from cut learning
Found: none
Needs: none
Changelog: Graph colouring proved within 10 s: clausal pseudo-Boolean rows enter clause-learning search as cover clauses, and learned clauses are minimized with every removed literal's reason checked (3COL and Instances3col 19/19, PB 75/77, QF_LIA 578/581)
Issue: met I1-I13; Done when held as written
Fact: Solver PB | 2026-12-20 at b4a6e4de: 3COL almost3reg-l040 40.13 G Ir (was 70.61 G at eb994a815), 95356 conflicts; `run` at the build-time budget still stops 3COL almost3reg-l040 and Instances3col l045 at 1024 cases (65536 conflicts, about 95500 needed), `compare` scores them solved
Friction: the shell's `join` is shadowed by benches/overlap's join binary (it panics on text keys); awk did the per-family diff
Disk freed: none; target/nikaia-project-tests 569M, / 37G free, no new cache entry over 100 MB
Reviewed: 1e5cd20ed6d60751b79b3719903430fce889d5eb99b638e917e50dac649ed9a1
Pushed: local ab7680edac3e17c8b81e695441366d48689e883f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
