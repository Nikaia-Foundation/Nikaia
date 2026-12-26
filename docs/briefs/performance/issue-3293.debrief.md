1. **What cost the most:** pinning cvc5 and z3. The GitHub API gave 403, so I had to guess the release asset names, download both binaries and check their sha256 by hand. After that, the test seam for "fixed SolverRun values" in a script test. I solved it with `--runs`/`--record`, which also became the CI cache. Each fmt wrap of a long condition cost a round as well.
2. **What I looked up:** that `with` is a reserved word; the layout of `bench-history` (the `points`/`y_of`/`table` flow, the legend); the existing `SOURCES.md` table. I also had to find out that `bench-history` is not lowered, so neither `lower-std` nor a cargo build was needed. The brief could have said that outright.
3. **Checks:**
   - Run: the solver_* and bench_history_* tests, `pre-push` per step, a YAML parse, a callgrind smoke test with the pinned binaries, and a local simulation of the workflow step cold then warm (237 s / 26 s, same rows).
   - Wasted: none really. The smoke run and the simulation overlapped somewhat.
4. **One change to the brief:** for an item that adds a pinned external binary, name its release URL pattern and asset name. The checksum then takes one download, with no guessing.
5. **What the issue lacked:**
   - `rules-gap`: no named test seam for "fixed SolverRun values"; the issue asked for the test without saying how a script test injects runs.
   - `knowledge: Core | tools/bench-history.nika and scripts/*.nika are not lowered, so changing them needs no lower-std and no cargo build.`
   - `broke I9`: *Done when* needs a dispatched Actions run, which a builder without GitHub access cannot do.
6. `Fact: Core | nikaia fmt wraps a long && / || condition badly; split it into a helper or a continue guard before running fmt.`
   `Fact: Core | with is a reserved word in Nikaia; it cannot name a variable.`
7. `Fact: Solver | scripts/solver.nika compare --instructions --tsv --files tests/solver/sample prints solver FAMILY ours|z3|cvc5 MEDIAN WRONG; --record FILE / --runs FILE store and replay runs.`
   `Fact: Solver | 2026-12-06 ba9bd168, sample, callgrind medians: QF_LIA ours 7.45M, z3 24.5M, cvc5 50.4M; QF_LRA ours 1.09M, z3 9.00M, cvc5 17.7M; wrong 0.`
   `Fact: CI and caches | bench-history.yml keeps z3's and cvc5's runs in solver-runs.tsv on the history branch, keyed by both versions and the sample's sha256 (2026-12-06, eff22109; simulated locally: cold 237 s, warm 26 s).`
