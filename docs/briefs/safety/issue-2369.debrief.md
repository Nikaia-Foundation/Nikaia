1. **What cost the most:** the build cycle (two `lower-std` runs and a build) and the test runs. The code search itself took about 5 turns.
2. **What I looked up:** where the `process::run` sink sits (`prover_raw_sink`, line ~2698; the issue pointed near `raw_sink_guarded`). Also the shape of `FPart`, and the fact that the path sinks decide "joined" from the syntax alone.
3. **Checks run:**
   - Useful: the issue probe on the old binary, a probe of the binding form, edge-shape probes, the fails-before run, the `raw_sink`/`guard` filters, pre-push.
   - Wasted: the 8 tests whose output records the program sink. Two of them were already red on develop, and I spent a second run proving it.
   - Also wasted: my first test draft called `cli::args().count()`, which doesn't exist (NK1171).
4. **One change:** give the issue's *Locations* the exact line of the sink branch (`prover_raw_sink`, `callee == "process::run"`), not a neighbouring function.
5. **What the issue lacked:**
   - rules-gap: it didn't say whether `f"{k}/x"` (the guarded name first, relative to the working directory) is admitted. ADR D14's "with a clean part before it" settles that it isn't, but the path sink admits any joined text. I chose to require a clean part first.
   - knowledge: Tests and the gate | `migrate_views3_writes_keep_from_the_ledger` and `nikaia_test_warms_the_program_std` are red on develop (2026-11-20).
6. **Traps for the next builder:**
   - Fact: Tests and the gate | `cli::Args` has no `count()`; in a test, write a branch that never runs as `if cli::args().nth(5) != null { ... }`.
   - Fact: Core | The binding carry of D14 (`let kept = f"{root}/{k}"`) is not built for path or program sinks yet (#2358), so a probe through a binding still gives NK1308.
