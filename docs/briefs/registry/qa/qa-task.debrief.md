1. **Time:** little was lost. The log tail showed only one of the 6 failing tests, so I had to read `drive.nika` to rebuild the driver's filter set and confirm all 15 pass.
2. **Looked up:** how `drive_round_filters` picks the tests, and that editing a `tools/registry` source makes its ledgers stale (`nikaia build` there rewrites them).
3. **Checks:** `--filter registry_` (8 tests) was wasted, since the 15-test run covered it. The warnings check, the 15 tests and pre-push were all needed; the first pre-push was red only for the stale ledgers.
4. **One change:** have the driver put the exact `nikaia test --filter …` command and every failing test's name at the top of `qa-input.txt`.
5. **Brief lacked:**
   - The names of all failing tests: `rules-gap`.
   - The filter command of the red step: `knowledge: Scripts | A short check's test filters are the changed tests plus named and area filters (drive_round_filters in scripts/drive.nika), and qa-input.txt's log tail may name only one failing program.`
6. Fact: Core | A new compiler warning in a tool is also printed into the output of tests that build that tool, so fix the warning before reading the test diffs as separate failures.
   Fact: Scripts | After editing a `.nika` under `tools/registry`, run `target/fast/nikaia build` in that directory and commit the rewritten ledgers, or pre-push's `derived` step is red.
7. Fact: none
