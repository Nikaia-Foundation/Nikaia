Result: done
Files: none
Commit: none
Body: Closed as by design, nothing committed. `rephase` in `packages/logic/src/sv_sat.nika` leaves out kissat's local walk (W) on purpose: its doc comment says "The local walk of kissat's cycle is left out", written with the two modes in eacf3a6f9 ("logic: the SAT search takes turns between a focused mode ... ", Part of #4434), and the test "rephasing cycles original, inverted, best, flipped, best" pins the five-step O I B F B cycle (`0000 1111 1010 0101 1010`, rephases 5, next_rephase 6000). That test passed today on target/fast/nikaia built from HEAD 2b6a279df. The Found's probe (the `rephases N` count of `sv_dimacs_line_limited(..., true)`) prints only a count, so no program shows a wrong output here. "Would a walk help" is a feature with a measurement, not a defect: building a ProbSAT walk over the irredundant clauses that seeds the phases from its best assignment, then running `compare --sat` on the 128-file SAT Competition 2025 sample, needs its own feature issue with a Done when.
Pushed: none
Tests: packages/logic `nikaia test --filter "rephasing cycles"` passes (1 passed); nothing else, since nothing changed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: broke I5: the Found's probe (a `rephases N` count) shows no expected against actual output, because there is no defect, only an open question; broke I8: the bug template's To build and Done when do not fit a feature, so nothing says what to build or measure for a walk; rules-gap: a `Found:` that asks a research question ("no figure yet on whether X would help") should be filed as a feature or research issue with a measurement Done when, not as a bug
Owner: none
Comment: #4472 Closed as by design: `rephase` (packages/logic/src/sv_sat.nika) leaves the walk out on purpose (its doc comment, eacf3a6f9, Part of #4434), and the test "rephasing cycles original, inverted, best, flipped, best" pins O I B F B and passes on 2b6a279df. Whether a walk helps belongs in a feature issue for the SAT search lane: a ProbSAT walk over the irredundant clauses in the stable mode's rephase cycle (kissat's W), seeding the saved phases from the walk's best assignment, done when `compare --sat` on the 128-file sample is recorded in docs/solver-research.md against 8183e862 (24 solved, PAR-2 100.9 s).
Friction: none
Disk freed: none; target/nikaia-project-tests 430M, / 52G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhdMobXXsAux3BCrrzj
Supervisor: accepted (closed by design); the walk is filed as feature #4496 (ready, sat-search), #4472 closed not_planned.
