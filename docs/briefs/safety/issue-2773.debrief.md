1. **What cost the most:** waiting on the build cycle: the old binary's `lower-std`, the fast build and the second `lower-std`, about 5 to 10 minutes. After that came the background test runs. Reading `prover_walk.nika` took 4 reads (`raw_sink_part`, `raw_sink_through`, `raw_sink_checked_parts`, the pass loop). Nothing went in circles.
2. **What I looked up that the brief could have handed me:**
   - The tests from the earlier run on this (#2524) to model mine on.
   - How `warn` lets a finding through (`project_check_let_raw_sinks_through` and its unchecked note).
   - That the pass-2 loop clears `findings` and `raw_paths` on every round.
   - The issue named the function but not these neighbours.
3. **Checks:** the issue's probe plus 3 more shapes on the old binary, then the cycle, the probes again on the new binary, the 3 new tests under `--both-settings`, the fails-before run on the old binary, about 12 filtered test runs, clippy and pre-push. Wasted:
   - One `--bless` run: `nikaia test --bless` does not create a missing `.stderr`, so I had to `touch` it first.
   - The `is_operand` filter, which matched no test and returned exit 1.
4. **One change that would have saved the most:** a line in builder.md saying that `--bless` records only into an existing `.stdout` / `.stderr`, so a new refusal test needs an empty `.stderr` created first.
5. **What the issue lacked:**
   - `knowledge: Ledger and bounds proofs | Pass 2 runs prover_bodies until nothing changes and clears findings and raw_paths each round, so a decision that needs every call must run at the end of prover_bodies (while not collecting).`
   - `rules-gap: the To build did not say whether a callee that passes the parameter on to a second function (A→B) counts; I built it as covered.`
6. Traps the next builder will meet:
   - `Fact: Core | nikaia test --bless does not create a missing .stderr/.stdout; touch the empty file first, then --bless.`
   - `Fact: Ledger and bounds proofs | In pass 2, raw_sink_part returns before carried_param for a function that is not pub, so callers' findings never reach the callee's site unless they are recorded in raw_sink_through.`
7. Where the next builder in this area should start:
   - `Fact: Raw sinks | Key code: prover_walk.nika raw_sink_checked_parts, raw_sink_through, raw_sink_carried_checks (new, c8be9405, 2026-12-03); project_check.nika project_check_let_raw_sinks_through decides warn against refused by raw_sink_unchecked_note.`
   - `Fact: Raw sinks | Tests: nikaia test --filter raw_sink (16 tests) and --filter outside (52 tests), both green at c8be9405 on 2026-12-03.`
