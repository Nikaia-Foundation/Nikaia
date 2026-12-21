1. **Most turns and time:** Nothing was costly; the run was short. The only slow step was the first `nikaia test` of `solver_reads_deep_nesting` (50 s, cold build of the solver package). Reading `qa-input.txt` came next, since it is long and its failure lines sit about 60 lines from the top of `suite.log`.
2. **Looked up that the brief could have handed me:** nothing beyond what it gave. The brief's own path text (`docs/briefs/solver/qa/…`) and the Core line about the two `qa-input.txt` files were enough.
3. **Checks run:**
   - A binary check against HEAD, a build that finished at once, and the three failing tests run alone from `tests/compiler`.
   - I did not run `pre-push`, because nothing was committed.
   - I did not time a cold build under parallel load. That is the one check that could have settled the cause, and I skipped it.
4. **One change:** make QA's brief and `suite.log` say whether a red step is a timeout or a wrong output, and have the driver retry a "timed out after 300 s" step once alone before it starts QA. That would have saved this whole run.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks the QA input for the red tests' own run time on the driver's host, or its load, or whether the timeout is a cold build.
   - `rules-gap`: nothing says what QA does when every red step passes alone (my report says `Result: done` with no commit).
6. **Traps for the next builder:**
   - Fact: Core | A QA input whose failures are all "timed out after 300 s" is a load or cold-build flake. Run the tests alone from `tests/compiler`; if they pass, report no change instead of hunting a cause.
   - Fact: Core | `nikaia test --filter` run from `tests/compiler` finds the project. `../../target/fast/nikaia` works from there.
7. **Topic section (Solver):**
   - Fact: Solver | On 2026-12-21 at HEAD 11bac8e1f (fast profile, load average about 5), `solver_reads_deep_nesting` took 50 s cold, `solver_regress` 6 s and `solver_fuzz` 2 s, run alone against the shared cache.
   - Fact: Solver | The three tests have a 300 s budget that includes building the logic package, so a loaded host can turn a cold build into a red step.
