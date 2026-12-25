1. **Cost:** reading a `check.log` that ended at `nikaia check failed:` with no text, then two 90 s reruns (the check by hand, then the script) before looking at `dmesg`.
2. **Lookups:** `scripts/unproved.nika`, the parallel "beside" block in `scripts/drive.nika`, and `dmesg` for the kill; no ADR or language lookup was needed.
3. **Checks:** the script's `--check` on HEAD settled it; the direct `nikaia check` of the compiler sources before it was wasted. The kill's link to the red step rests on timing and process name, not on a matched PID.
4. **One change:** `qa-task.md` should say: for a failed step with no error text, run `dmesg -T | grep 'out of memory'` and rerun that step alone first.
5. **The input lacked:**
   - `knowledge: Scripts | a killed check makes unproved.nika print only "nikaia check failed:" with empty text, so read dmesg for an out-of-memory kill.`
   - `rules-gap`: the driver's input gives no exit status or signal for a failed step.
6. **Traps:**
   - `Fact: Scripts | drive.nika runs the unproved check beside logic-sound, perfgate, workspace tests and clippy, and dmesg on 2026-12-25 showed memory-cgroup kills of nikaia (07:10:31) and clippy-driver (03:03:51).`
7. **Work area:**
   - `Fact: CI and caches | scripts/unproved.nika -- --check run alone took 91 s wall (4 min 43 s user) and was current on all three packages, 2026-12-25, c975d53e9a.`
   - `Fact: CI and caches | the same check took 349 s and ended red in the parallel short checks of merge 270e6169, 2026-12-25.`
