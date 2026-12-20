Result: partial
Files: see the step reports (issue-4075-r3.step1.report.md: logic sources, lowered, ADR-270, test; step2: docs/solver-research.md)
Commit: 9cad8722 logic: pseudo-Boolean cuts go on through a clause's reason as a checked bound (ClauseBound), cuts picked only where no row mixes signs; 6d06579d docs: §3.3 measured
Body: ClauseBound(entry, lits, guards, multipliers) in SvStep/SvBook/log ("b"), sv_check replays it (ADR-270 rule 6), pb=through uses it in pb_learn at clause reasons; r2's capped root LP check dropped (cap_pivots, root_pivots, rooted), it recovered no SUMINEQ file at 0 or 100000 pivots; new feature SvBoundedFeatures.mixed gates the cuts pick (SUMINEQ back to #4018's 11/13); many sv_*.nika hunks are nikaia fmt reflow; still open: 9 colouring files (3COL almost3reg-l030/l040, left3reg-l050/l060/l070; Instances3col almost3reg-l030..l045) end at 10 s, z3 proves each in 0.3-5 s.
Part: #4075
Pushed: local 6d06579d (and 9cad8722)
Tests: logic package 98/98 (pseudo_boolean_cuts_through_clauses new: through proved 32, cuts/clauses unknown at 1024 cases; not run on HEAD, where pb=through does not exist); pre-push green; PB set at 10 s 66/77 (z3 77, 0 wrong, target/research/issue-4075-r3-pb.txt); QF_LIA at 10 s 571/581 (z3 572), the same answer as r1 on every file (target/research/issue-4075-r3-qflia.txt)
Gate: green
Deviation: ClauseBound carries guards and multipliers (each literal's atom row as row_i - 1 <= 0) rather than the supervisor's bare ClauseBound(id) with coefficient 1 and degree 1, because the clause's literals are atoms over rows, not 0/1 variables.
Deviation: the pick keeps pb=cuts, not through: on the 19 colouring files at 10 s, through proved 10/19 and cuts 11/19 (one run each).
Found: none
Needs: none
Changelog: Solver: a pseudo-Boolean cut can go on through a clause's reason as a checked bound (`pb=through`, proof step ClauseBound). The cuts pick is skipped where a row mixes signs, so SUMINEQ is back to 11/13 and the PB set is at 66/77.
Issue: wrong I7: the 2 SUMINEQ files lost at r1 are not recovered by a level-0 LP check (0/4 at root_pivots=100000); the partial checks during search recover them (pb=off proves Arity5houseP016 and Arity5pyramidP0032 in 0.1 s). Done when (19/19 colouring) is out of reach of this issue's items: ClauseBound gains no file.
Owner: none
Comment: #4075 r3: ClauseBound built and checked, but it gains no colouring file (through 10/19, cuts 11/19). The limit is conflict speed: about 1500/s on almost3reg-l030, and presolve is only 0.29 s of it. Callgrind on left3reg-l020 (4.63 G Ir): learn_conflict 29% (book combine and farkas 15%), proof check 21%, presolve 26%, pb_propagate 7%. Suspected cost: counter propagation over every occurrence of every learned cut, with no cut ever deleted. Proposed next issue: watched propagation and deletion of learned cuts.
Friction: col.sh counted "unsat*" while the rod prints "proved", so its totals had to be recounted by hand; nikaia check takes no --project (tried `nikaia check --project packages/logic`: unexpected argument).
Disk freed: 0 (avail 41G before and after; target/nikaia-project-tests absent)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
