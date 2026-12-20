Result: blocked
Files: none
Commit: none
Body: Nothing built or committed. The order asks for a new proof step kind `lineality-split` in `sv_proof`/`sv_check`, but ADR-solver-reformulation-v1 D1 says "No new step kind exists without its own decision", and no ADR or amendment admits this step (grep of docs/ for "lineality" finds only docs/solver-research.md). The issue cites D1 as its ground, but D1 lists only `Combine`, `Extend` and `Round` chains. Writing the split in existing steps is not workable: the cut query's log is over the original columns x, and a shift y = x - q·l (q = ⌊x_j/|l_j|⌋ from `Extend`, each y_i an `Extend` with m=1) would mean renaming every column and atom source of the cut log and adding a `Combine` per atom bound, so that is no chain of D5 steps either. A second record is also missing: sv_check.nika has 1455 lines, and ADR-270 D5 caps the checker at 1 500 lines ("a rule that would push it past needs a record"). The step's check needs about 70 lines (A·l = 0 against every atom, l primitive, the cut shape: `-x_j+a<=0, x_j-b<=0` with b-a+1 >= |l_j|, or `c·x+k = 0` written as two rows with c·l = ±1, appending the cut atoms and unit clauses as extra query inputs) plus its two tests. Planned design, ready once decided: `SvStep::Lineality(l, cuts)`, allowed only at the head of a log (before any other step, so no Extend or Split column exists to break the shift). It makes no entries, and `Input(c)` for c >= n reads its unit clauses, so `sv_strategy_lineality` returns `Proved(cnf.query, lineality steps ++ cut log)` unchanged. In trimmed mode its clauses are entries n.. (sv_trim: always kept, next_entry starts past them). Text word for sv_ask's log format, and sv_step_kind "lineality".
Fixes: none
Pushed: none
Tests: none run (nothing changed); probe not needed: the issue names none, #4016 closed
Gate: green
Deviation: none
Found: none
Needs: supervisor decision: a new ADR-270 D5 step kind `Lineality(l, cuts)` (ADR-solver-reformulation-v1 D1 refuses a new step kind without its own decision; no decision yet), and a record that lets sv_check.nika grow past ADR-270 D5's 1 500 lines (now 1455; the rule and its tests need about 120), or a decision to move the tests out of sv_check.nika
Changelog: none
Issue: broke I6: the issue orders a new proof step kind that ADR-solver-reformulation-v1 D1 says needs its own decision, and names no decision; wrong: To build 2 says "refutations of all cases", but the bound and equality cuts are alternative reductions, and one refuted cut query alone refutes the original (any model x of Q shifts by t·l into the cut); broke I4: no probe and no measure command for sage8/sage14
Owner: none
Comment: none
Friction: the run was interrupted once after the reading turns; nothing was lost, since nothing had been edited
Disk freed: none; target/nikaia-project-tests 569M, / 43G free of 252G
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
Needs: #4190
