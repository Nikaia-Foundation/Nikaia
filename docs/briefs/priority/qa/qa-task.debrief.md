1. **Time and turns.** Re-running the three failed tests one by one on their own cost the most: about 4 minutes of wall time, and `drive_cleanup` and `target_has_answers` took 123 s and 105 s of that. Reading `qa-input.txt` took only two calls.

2. **Look-ups the brief could have handed me.** None needed. The input file held the failing lines, and the timeout reason was in the log tail.

3. **Checks.** I ran the three failed programs singly with `nikaia test --filter`, and all passed. None of that was wasted, since it was the only way to tell a real failure from a timeout. I skipped the full suite, `pre-push` and clippy because nothing changed.

4. **One change.** Add a rule to `qa.md` for a red step that only shows "timed out after 300 s". The QA agent should run those tests alone and, if they pass, report load. It should also name what to check about the machine, such as other agents running a build or `lower-std`. Add to the driver that it logs the load average and the duration of each test in the red step.

5. **What the issue lacked.** `complete`. The brief and the input were enough. A per-test duration list for the failed jobs would have helped, but no rule asks for one, so that is `rules-gap`.

6. **Trap for the next builder.**
   - Fact: Core | A QA input whose failures all read "timed out after 300 s" is probably load: run each failed test alone, and if it passes, report `Result: partial` with no commit and name `Friction:` for the slow tests.

7. **Topic figures.** I worked in no topic section, but I measured two tests alone. Both are on `target/fast/nikaia` from 2026-12-20, one compiler commit behind HEAD (5811bd5d8).
   - Fact: CI and caches | `drive_cleanup` took 123 s and `target_has_answers_each_named_level_at_build_time` took 105 s when run alone against a 300 s test limit, 2026-12-20, `target/fast/nikaia` one compiler commit behind HEAD (5811bd5d8).
