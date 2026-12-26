Result: partial: 3clocks and 8clocks already proved and pinned at HEAD; 9clocks main_invar.induct waits for the big-number fall-back of ADR-270 D11 (decided 2026-11-22 on #2671, not built)
Files: none
Commit: none
Body: Nothing committed. clocksynchro_3clocks.main_invar.base and clocksynchro_8clocks.main_invar.base were fixed by "solver: a simplex pivot whose row leaves i64 is combined in double width and reduced by its gcd" (Fixes #2307) and are already pinned: 3clocks in tests/compiler/tests/solver_sample (proved 39, certificate checked), 8clocks in tests/compiler/tests/solver_regress (proved 79), both added by "solver: QF_LRA clock_synchro 8clocks joins the regression set" (Fixes #2400), whose run showed both go back to unknown (overflow) with the exact fallback turned off. 9clocks main_invar.induct (z3 times out too): traced by #2400's run and "Simplex: a pivot that leaves i64 waits for another violated row" (Part of #2101) to feasible's overflow with every pivot of every violated row leaving i64 even reduced (entries up to 72 bits, gcd 1), so by the D11 text before 2026-11-22 the answer unknown (overflow) was by design; the owner's amendment of D11 (#2671) now adds a budgeted big-number fall-back (std BigInt, Part I 2.2), a multi-file std and simplex build that does not fit this run.
Fixes: none
Pushed: none
Tests: target/fast/nikaia (built after HEAD 5dc2644ec) `nikaia run scripts/solver.nika -- run tests/solver/sample/qflra/clock_synchro/clocksynchro_3clocks.main_invar.base.smt2` gives `proved 39`, certificates checked 1; same for tests/solver/regress/clock_synchro-clocksynchro_8clocks.main_invar.base.smt2 gives `proved 79`; the issue's `compare --files target/smtlib/qflra/clock_synchro` could not run: target/smtlib is absent in this checkout (`no such file or directory`), so 9clocks was not rerun
Gate: green
Deviation: none
Found: none
Needs: #2671
Changelog: none
Issue: broke I13: the Found was filed after the commit that Fixes #2307 had already made 3clocks and 8clocks pass (#2400's run recorded it the same day), so two of its three files were stale; wrong I7: the suspected sv_num.nika is only where the overflow is detected; the cause is rows whose entries leave i64 even gcd-reduced in SvSimplex::feasible (sv_simplex.nika), already traced by #2400's run
Owner: none
Comment: #2671 QF_LRA clock_synchro clocksynchro_9clocks.main_invar.induct is one file the big-number fall-back should answer: every simplex pivot there forms rows with entries up to 72 bits (gcd 1) even reduced (traced in #2400); 3clocks and 8clocks of #2397 are already proved since the fix for #2307
Friction: target/smtlib (the issue's probe corpus) is absent from the shared checkout, so the issue's compare command answers `no such file or directory: target/smtlib/qflra/clock_synchro`
Disk freed: none (cache 1.8G, / 13G free, no new entries over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-11-22: accepted partial; 3clocks and 8clocks are proved and pinned since the fix for #2307 (#2400); 9clocks waits for "LRA simplex: resume in BigInt after an i64 overflow, with a budget" (#2707), the build of #2671; #2397 is set to blocked.
