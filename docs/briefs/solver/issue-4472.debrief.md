1. **Most cost:** almost none. It took about 5 turns to see that `rephase` isn't on HEAD at all, then to find it on `origin/queue/sat-search` with `git log --all` and `git branch --contains`.
2. **Looked up:** where #4434's code is, meaning its commit (eacf3a6f9) and its queue ref. The brief and the dependency-state list said #4434 was open, but not that the code the issue names lives only on another lane's queue.
3. **Checks:** grep for `rephase`/`walk` in `sv_sat.nika` and the package, `git log -400 --grep` (nothing on HEAD), then `git log --all` and `branch --contains` (these settled it). Disk figures at the end. Nothing was wasted, and I built and probed nothing.
4. **Change that would save most:** have the driver hold back an issue filed from a run's `Found:` until that run's issue (here #4434) is closed or its commits are on the lane's HEAD. A Found about code that isn't merged yet can't be worked on.
5. **What the issue lacked:**
   - `broke I3`: no "Needs #4434", although it extends code that exists only under the open #4434.
   - `broke I7`: no cause and no expected result. It is a feature question ("would a walk help?") filed as a defect.
   - `rules-gap`: no rule asks a measurement issue for its instance set and measure command (`scripts/solver.nika run ...`) or for a stop or accept threshold.
6. Fact: Core | An issue the driver files from a run's `Found:` may name code that is only on that run's queue ref (`origin/queue/<lane>`), not on develop; `git branch -a --contains $(git log --all -1 --format=%h -i --grep=TOPIC)` shows where it is.
7. Fact: Solver | As of 2026-12-21, the SAT focused/stable modes and `rephase` (O I B F B, `rephases` count on the `sv_dimacs_line*` stats line) are in eacf3a6f9 on `origin/queue/sat-search` (Part of #4434), not on develop 7c3d351fd.
