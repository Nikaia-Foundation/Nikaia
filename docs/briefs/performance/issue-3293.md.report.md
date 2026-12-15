Result: done
Files: .github/workflows/bench-history.yml tests/solver/SOURCES.md
Commit: bench-history workflow: count the solver against pinned z3 4.15.4 and cvc5 1.4.2 daily, their runs kept per version
Body: 40e13885 solver.nika compare --tsv/--runs/--record; ba9bd168 bench-history page solver panel and table (ours over z3 and cvc5 per logic, wrong answers ringed); this commit installs z3/cvc5 (sha256-checked, pins in SOURCES.md), runs compare --instructions --tsv on tests/solver/sample, keeps z3/cvc5 runs in solver-runs.tsv keyed by both versions and the sample's sha, page gets --solvers; site-build.sh alt text still names Rust only
Fixes: #3293
Tests: solver_compare_tsv (new; HEAD's script fails "no such file or directory: --tsv"), bench_history_page (reblessed, additions only; fails on HEAD), solver_compare_reasons, solver_targets, solver_run, solver_sample, bench_history_append green; workflow solver step simulated locally with the pinned binaries: cold 237 s, warm (kept runs) 26 s, same rows; pre-push green
Gate: green
Deviation: z3/cvc5 cache is a file on the history branch (solver-runs.tsv, keyed by versions + sample sha) instead of actions/cache, so it survives the 7-day cache eviction of a daily job
Found: none
Needs: none
Changelog: Daily benchmark history counts the solver against z3 and cvc5: per logic the median instructions of ours, z3 4.15.4 and cvc5 1.4.2 on tests/solver/sample and the wrong answers, drawn as a solver panel and table on the bench page (#3293)
Issue: broke I9 (Done when needs a dispatched Actions run)
Comment: #3293 Built; Done when needs one dispatch of bench-history.yml (Actions), then the page should show the solver panel; local run of the step 2026-12-06 at ba9bd168: all ours 2.21M, z3 14.2M, cvc5 19.0M, wrong 0
Fact: Solver | 2026-12-06 ba9bd168, sample, callgrind medians: QF_LIA ours 7.45M z3 24.5M cvc5 50.4M; QF_LRA ours 1.09M z3 9.00M cvc5 17.7M; wrong 0 everywhere
Friction: none
Disk freed: scratch z3/cvc5 downloads and target/bh3293 removed; target/nikaia-project-tests 2.9G, / 8.9G free, no new cache entry over 100 MB
Reviewed: 12d76a23836cf3d01088a1af7057bcc9b410e2fa3d0cc209c40269e4d177c212
Pushed: local eff221098f65d606527c9bc1ac93e3171e6226a7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
