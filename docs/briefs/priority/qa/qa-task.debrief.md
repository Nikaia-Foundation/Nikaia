1. The run was short, about 8 turns. Most of the time went to the two test runs, about 2 minutes each. Reading the 23 KB input to find that only two tests failed, both on a 300 s timeout, cost some turns too.

2. I looked up nothing in ADRs or the language. The brief could have said that the input is a stale log tail. It could also have said that the earlier QA run's prover fix (`5811bd5d8`) is already in HEAD, which would have told me to reproduce the timeouts first.

3. I ran `drive_cleanup` and `target_has_answers` alone with `--filter`, and both passed. Neither was wasted. I did not check whether `target/fast/nikaia` included the newest commits. Its mtime (07:39) predates them, though the tests passed anyway. I should have rebuilt first.

4. In the brief, I would tell QA to reproduce a timeout alone and compare the time to the limit. If the test passes alone, the run ends with `Result: partial` or `done`, and no cause hunt starts. A line saying whether the input predates HEAD's newest fix commits would also help.

5. `rules-gap`: no rule asks the driver to say how long each timed-out test takes alone, or the suite's load at the time.
   `knowledge: Core | A 300 s test timeout in the suite log can be pure load; run the test alone with --filter first.`

6. Fact: Core | `qa-input.txt` can describe a red run that an earlier QA commit already fixed; check `git log` since the log's time and rerun the failing tests alone before looking for a cause.
   Fact: Core | `drive_cleanup` and `target_has_answers_each_named_level_at_build_time` each take about 110 s alone (2026-12-20, 90383882c), so they time out at 300 s under a full parallel run.

7. Fact: none
