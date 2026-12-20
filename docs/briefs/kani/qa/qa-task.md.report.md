Result: partial
Files: none
Commit: none
Body: nothing committed. The red steps are solver_run, solver_regress and solver_sample. No commit of the Kani batch touches packages/logic or tests/solver (git diff origin/develop HEAD is only packages/logic/rod/nikaia.contracts and .lock), so the red comes from the solver lane's commits already on develop (develop-blamed.txt). The tests reproduce on target/fast/nikaia.
Body: only one difference is an answer regression: tests/solver/exact/sat-seeds-unbd-sage2.smt2 is `refuted 9780/walk` in the expectation and `unknown (cases) 217246/walk+lineality` now. The other diffs (regress clock_synchro 79->158, carpark 209->273, spider 714->782, sample seeds PAR-2) change work counts only, answers equal; they need a re-record by the solver lane once sage2 is settled.
Body: bisect of sage2 over packages/logic (git archive copy + scripts/solver.nika run FILE): 40aa36d18 (before 3ab7d2f39) refuted 9780/walk; 3ab7d2f39 (lineality pre-pass) unknown; same commit with `lineality: "none"` refuted again; so the pre-pass is the first cause. HEAD with lineality none is still unknown (6700/walk), and b3cdc7065 (Hermite, cut_family turns) with lineality none is unknown while fca3aa72d and 7caa5b923 with none are refuted: a second cause, the turns/Hermite search.
Body: run budget is 1024 cases (DBG at HEAD: walk-first spent 256, then search). A try of a quarter reserve for the walk after (budget/4, rest = budget - min(work, budget-reserve)) did not bring sage2 back (pre-pass work 217246 units far over the cases).
Fixes: none
Pushed: none
Tests: solver_run, solver_regress, solver_sample reproduce red on HEAD; no change made
Gate: green
Deviation: none
Found: none
Needs: the solver lane (#4016 lineality, #4017 Hermite turns) to settle sage2 in tests/solver/exact, then re-record the three .stdout counts; I could not explain why my path-marker edits in the 40aa36d18 copy never showed in the rod output (the output stayed `walk`), so where the old answer came from (walk-first or walk after) is not confirmed. Suspected: sv_strategy_run / sv_strategy_lineality / sv_strategy_turns in packages/logic/src/sv_strategy.nika.
Changelog: none
Issue: complete
Friction: scripts/solver.nika run ignored source edits visible in the binary's strings for the old copy (path stayed "walk"); stderr of the rod is not shown.
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
