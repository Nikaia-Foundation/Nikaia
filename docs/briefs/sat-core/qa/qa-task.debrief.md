1. **Most turns:** Finding which short check was red. `qa-input.txt` held only the tail of warning output. I ran warnings, pre-push and the two named tests (all green) before I read `drive.nika` and saw that a pinned lane's short check is the whole package's tests under the pin. The whole-package run was slow, and I started a second one while the first was still going ("Text file busy").
2. **Looked up:**
   - `drive_launch` → `drive_pin_tests` → `drive_package_tests`, to learn what a pinned lane's short check runs.
   - `pin.txt`, for the pinned binary's path.
   - Which commit changed the strategy table: I found `fe0289935` with `git log` on `sv_strategy.nika`.
   - The brief could have said that a `Gate: red short-checks` with only warning output in a pinned lane means the whole-package `nikaia test` under `target/pin/<lane>/nikaia` failed. It could also have named the failing tests.
3. **Checks:** Wasted: `warnings.nika` (twice), `pre-push.nika` with nothing staged, and the first two filtered runs of the SAT-core tests. Useful: the whole-package run with the pin, the same tests on a `git archive` copy of `5b8bd2e61`, and the re-record. I did not rerun the whole package after the re-record.
4. **Change:** `drive_short_red` should put the failing step's name and the FAILED program lines at the top of `suite.log`. `qa-input.txt` should list the failing tests rather than the last 200 lines of output. The prompt also shows that `Gate: red short-checks` is not the output's first line.
5. **Issue lacked:** `complete`. The SAT-core builder's report already named the four red tests and said they were red on HEAD too. `knowledge: Core | A pinned lane's short check is the whole package's tests with the pinned binary, so QA runs that, not warnings or pre-push.`
6. **Traps:**
   - Fact: Scripts | The second of two `nikaia test` runs in one package at once fails with "Text file busy", because they share `target/nikaia/bin/<pkg>`; a backgrounded run keeps going after the tool call returns.
   - Fact: Scripts | A package `nikaia test` rewrites `nikaia.lock` (toolchain, source hash), which you leave out of your commit.
   - Fact: Probes | When a test fails on the pin and on a `git archive` copy of the commit before the batch, the cause is on `develop`. Look at `git log -- <package>/src` for a merged behaviour change (here `fe0289935`) before suspecting the batch.
7. **Next builder in logic:**
   - Fact: Solver work | `fe0289935` (2026-12-20): the strategy table applies only under a step budget, and package tests run at steps=0. Outputs recorded with `/walk` or `1/walk` come out as `0/pre:l2f0` or a plain count. I re-recorded the four `a_bv_*` stdouts in `9d54041a` (local, 2026-12-20).
   - Fact: Solver work | Whole-package run: `cd packages/logic; ../../target/pin/sat-core/nikaia test`. 127 programs ran (2026-12-20, pin `96d83623`): 123 passed and 4 failed before the re-record.
