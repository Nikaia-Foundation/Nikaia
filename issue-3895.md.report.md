Result: partial
Files: packages/logic/src/sv_proof.nika packages/logic/src/sv_ask.nika packages/logic/src/sv_trim.nika packages/logic/src/sv_check.nika packages/logic/src/sv_check_euf.nika packages/logic/src/sv_smtlib.nika packages/logic/src/sv_cnf.nika packages/logic/src/sv_egraph_theory.nika packages/logic/src/sv_smt.nika packages/logic/src/sv_rod_line.nika packages/logic/nikaia.contracts packages/logic/nikaia.derived packages/logic/nikaia.lock packages/logic/nikaia.proofs
Commit: logic: uninterpreted functions read and answered by the e-graph in the CDCL(T) search, explanations checked by congruence (ADR-solver-euf-v1 D1-D3, D5)
Body: Items 2 and 3 of #3895. The reader takes declare-sort (arity 0) and n-ary declare-fun: an application becomes a fresh column, hash-consed. sv_cnf_euf turns an equality over e-graph columns into one Eq atom; on integers, three clauses tie it to its two bounds. SvUf (sv_egraph_theory.nika) wraps fm/simplex/both. Equalities go to the e-graph; conflicts and propagations are logged as the new step EufClause, which sv_check_euf replays by congruence closure. The final check merges the class values and checks the function tables, else unknown. sv_smtlib_script still refuses applications for the old callers; only sv_smtlib_script_euf and the new engines (sv_euf_line) answer them. With applications, the fast paths, pre, lattice, encode and walk are off.
Part: #3895
Tests: packages/logic nikaia test 114 passed 0 failed. New test "uninterpreted functions are answered with checked answers": 5 QF_UF queries proved/refuted on new, new-fm and new-simplex, logs replayed by sv_check, models checked on the tables. Updated reader rows in "integer forms are read". scripts/pre-push.nika green.
Gate: green
Deviation: In sv_smtlib apply_uf I wrote `let boolean = fun.args[i] == "Bool"` before the match, because `match (xs[i] == "Bool", a)` lowered wrong on the pinned compiler (cd62d9d7). Another agent's fix (tests/compiler/tests/match_tuple_headed_by_an_indexed_compare) is landing; the local can be inlined after it.
Found: none
Needs: none
Changelog: The solver answers uninterpreted functions (QF_UF). declare-sort and declare-fun with arguments are read. The new engines prove such queries with logs checked by congruence closure, and refute them with models whose function tables are checked (ADR-solver-euf-v1).
Issue: wrong I7 in ADR-solver-euf-v1 D3. Its premise that the reader already writes integer equalities as Eq atoms is false: the CNF wrote them as two Le atoms, and sv_lit_bound gives null for a negated Eq. So sv_cnf_euf makes the Eq atom and ties it to the bounds with three clauses. Items left: 4 (D4 interface rounds: `(declare-fun g (Int) Int)(assert (= x y))(assert (> (g x) (g y)))` is unknown today, never wrong) and 5 (compare rows in solver-workload.md §9).
Comment: #3895 Items 2-3 built: QF_UF is proved and refuted with checked answers on new, new-fm and new-simplex. Left: 4, D4 model-based combination (QF_UFLIA such as g(x)>g(y) with x=y answers unknown (theory) now); 5, compare rows in §9.
Friction: At 06:00 another session stashed the whole shared tree, untracked files included, as stash@{0} "euf-wip". That took my uncommitted EUF work. I restored my packages/logic files with `git show stash@{0}:path` (no pop); stash@{0} still holds them, so popping it now would conflict.
Disk freed: none; target/nikaia-project-tests absent, / 43G free of 252G, no new cache entry over 100 MB. The commit lacks the Co-Authored-By trailer because the report put it on the Attribution: line itself, and commit.nika takes only the lines under it
Reviewed: 542dd4727a1249f5af972813edf0c8b928830cc45265ae70b9e6b168437aa6a4
Pushed: local f2febb01dce7a023ab5ed7197a01c11996ed6b05
Attribution: Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdZmgAcHsfeR6A3PQJ
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
