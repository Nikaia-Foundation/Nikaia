1. **What cost the most:** following one reading path through the engine: `sv_smt_engine_set`, then `sv_strategy_run`, then `sv_smt_search_cnf` and `sv_smt_run`. Finding every caller of `sv_smtlib_script` took more. Context ran out mid-design, and another session stashed the shared tree, which cost a restore.
2. **What I looked up:** the `SvTh` trait and `SvBoth` as a template (`sv_theory.nika:188`, `sv_smt.nika:192`). The `SvBook` fields. The fact that `a..b` is inclusive and `0..<n` is exclusive. The fact that the catch-all match arm is written `else`, not `_`. The eight callers of `sv_smtlib_script`. The fact that `nikaia test` shows `print` output only when the test fails.
3. **Checks:** the filtered package test and the whole package test (114 passed) were needed, and so was `pre-push`. One filtered run was wasted: it ran on the stashed tree and passed with nothing to test. One run with `assert(out == "")` was only there to see the output.
4. **One change:** builder.md should say that a `nikaia test` passing after an edit can mean the tree changed under you. Check `git status` and `git stash list` before trusting a surprising result.
5. **What the issue lacked:**
   - `wrong I7`: ADR-solver-euf-v1 D3 says the reader already writes integer equalities as Eq atoms. The CNF wrote two Le atoms, and `sv_lit_bound` gives null for a negated Eq.
   - `broke I5`: there was no list of the callers that must keep refusing applications (`sv_smtlib_script` has eight).
   - `rules-gap`: no rule asks the issue to point at the existing theory wrapper to copy (`SvBoth`).
6. **Traps:**
   - Fact: Core | In Nikaia `a..b` includes `b`; write `0..<n` or `for x in xs`, else an index goes out of bounds at run time.
   - Fact: Core | `nikaia test` shows a test's `print` output only when the test fails; to read the output, assert against an expected text.
   - Fact: Core | In `scripts/commit.nika` reports, put the first trailer on its own line under `Attribution:`; text on the `Attribution:` line itself is dropped (f2febb01 lost its Co-Authored-By).
7. **For the next builder in this area:**
   - Fact: Solver EUF | `packages/logic/src/sv_egraph_theory.nika` (`SvUf` over any `SvTh`), `sv_check_euf.nika` (the `EufClause` replay), `sv_cnf.nika` `euf_atom`, `sv_rod_line.nika` `sv_euf_line`; with applications, the fast paths, preprocessing, lattice, encoding and walk are off.
   - Fact: Solver EUF | 2026-12-20 f2febb01: 5 QF_UF queries are proved or refuted on `new`, `new-fm` and `new-simplex`. `g(x)>g(y)` with `x=y` answers `unknown (theory) 4`; it needs D4's interface equalities (item 4).
   - Note: the report and `sv_egraph_theory.nika` changed on disk after my commit f2febb01; that edit is someone else's, and I have not read it.
