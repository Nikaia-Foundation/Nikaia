Result: done
Files: scripts/solver.nika tests/compiler/tests/solver_compare_tsv.nika tests/compiler/tests/solver_compare_tsv.stdout
Commit: solver.nika compare --tsv: the solver rows of the daily benchmark history, per logic and solver
Part: #3293
Changelog: `scripts/solver.nika -- compare --tsv` prints per SMT-LIB logic and solver the median instructions over the files every solver solved and the count of wrong answers, as rows of the benchmark history; `--record FILE` writes each run, `--runs FILE` takes recorded runs instead of running them.
Reviewed: 3a28fe24fdb087be585e821adc0accf4b1cb2d382dbfe980e389d2c1815f9f2f
Pushed: local 40e138854c7a616ecd651fcfa1cbe13a1a1f1b9d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
