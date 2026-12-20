Result: done
Files: packages/logic/src/sv_elim.nika packages/logic/src/sv_pre.nika packages/logic/src/sv_proof.nika packages/logic/src/sv_sat.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_strategy.nika packages/logic/src/sv_theory.nika packages/logic/tests/smtlib/shared_memory_5.smt2 packages/logic/tests/the_elimination_runs_once_per_row_set.nika packages/logic/tests/the_elimination_runs_once_per_row_set.stdout packages/logic/tests/pseudo_boolean_cuts_are_deleted.stdout packages/logic/tests/a_check_that_crosses_to_bigint_often_keeps_its_stack.stdout packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: the equality elimination runs once per row set: a query's later searches take the preprocessing's book, and the Fourier-Motzkin check the elimination it made
Body: sv_strategy_run carries an SvPreMemo through its stages (lineality cuts keep one memo each). sv_smt_search_cnf reuses the book and SvPre kept after sv_fast+sv_pre when (fast, steps) match, and skips both. sv_pre stores its elimination (unit lits, held, solved) in SvBook.elim, and SvTheory.check takes it when the trail equals those literals and facts are empty. SvBook.eliminations counts sv_eliminate runs, and --stats prints `, eliminations N`. Four stats pins gain that suffix and nothing else.
Fixes: #4286
Tests: logic package 118/118 green (5 pins re-blessed or edited, only `, eliminations N` added); new the_elimination_runs_once_per_row_set prints "refuted / eliminations 1", and fails on a HEAD copy (no eliminations line; HEAD's trace ran it 3 times); entry trace with one sv_eliminate each on BART-PT-030-RF-00 (was 3), BART-PT-040-RC-00 and Referendum-PT-1000-RC-00 (was 2), answers unchanged; callgrind on BART-PT-030-RF-00 new:cases=1099511627776 26.6 G (was 67.5 G, target 45 G); compare on QF_LIA (z3/cvc5 runs from #3901's record of 2026-12-20): 581 files, wrong 0, disagree 0, ours 575 solved
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Solver: the equality elimination runs once per row set: the searches of a query's later strategy stages take the preprocessing done before them, and the Fourier-Motzkin check reuses its elimination (BART-PT-030-RF-00 67.5 G to 26.6 G instructions); `--stats` prints the eliminations
Issue: complete; the theory reuse needs a trail equal to the pre-pass's unit literals, which holds on the SMPT nets; other trails (multiplier_prime_6, Eratosthenes-PT-010) are other row sets and still run one elimination each
Owner: none
Comment: #3901 the equality elimination runs once per row set now (#4286): BART-PT-030-RF-00 26.6 G instructions (was 67.5 G), same answer refuted 184
Friction: compare lost RwMutex-PT-r0010w1000-RF-00 (unsat to timeout at 10.6 s), but that file takes 8.3-9.6 s on both the old and new rod (callgrind 85.86 G old, 85.51 G new), so it sits on the 10 s limit and gives a false loss under load
Disk freed: 9.6M scratch; target/nikaia-project-tests 569M; / 39G free of 252G (45% used); no new cache entry over 100 MB
Reviewed: 1c069e28482cef39654b774c29c7268d9635b7496ad1ed4695a5c1639ca944df
Pushed: local e9ec4b04c89454736cda05226366f9a4d07a298d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfDULz92b3pCHuS9ox
