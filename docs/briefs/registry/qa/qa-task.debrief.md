1. **Time:** about 9 minutes waiting on the solo clippy and test run, in one `sleep 590`. The diagnosis itself took only a few turns.
2. **Lookups:** how the driver runs its short checks in parallel (`scripts/drive.nika`: `drive_beside_judged`, `drive_check_judge`), and that the red step was an OOM kill, which only `dmesg` showed.
3. **Checks:** clippy alone was needed. The eight `it` tests were mostly wasted, since they came from the older 03:07 `check.log` for 3e0235baac, not from this red.
4. **Best change:** the QA brief should say that a red step ending in `signal: 9, SIGKILL` is a machine kill: check `dmesg`, rerun that step alone, and report without searching the commits.
5. **What the input lacked:**
   - `knowledge: Core | In qa-input.txt the red is in suite.log; check.log and check-result.txt may be from an earlier mark check on an older commit, so compare their times and SHA first.`
6. `Fact: Core | A check step ending in "signal: 9, SIGKILL" is the memory cgroup (about 13.4 GB) killing a build run beside the driver's other checks, not a code error: confirm with dmesg and rerun the step alone (600c5396f5, 2026-12-26).`
7. `Fact: none`
