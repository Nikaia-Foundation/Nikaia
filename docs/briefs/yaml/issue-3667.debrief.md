1. **Cost:** a `nikaia fmt` on `scripts/drive.nika` reformatted the whole file, about 1,000 lines. I had to rebuild the diff from HEAD, which took about 4 turns. Two slips with the reserved word `test` (as a parameter and as a loop name) cost two more check rounds.
2. **Looked up:** where the driver runs its short checks before a push (`drive_launch`, then `drive_land`). I also needed the exact text `project_tests_promote_known` prints, to parse it. The issue could have named both.
3. **Checks run:** the hand run of `--known`, which was useful and gave the timing; `nikaia check` on the script; `drive_known` and `drive_actions`; the 47 tests that name `drive.nika` (about 10 minutes); `pre-push`.
   - Mostly wasted: the 47-test run. Most of those tests only exercise other subcommands. A filter of `drive_actions` plus the new test would have been enough.
4. **One change:** builder.md should say that `nikaia fmt` applies only to `crates/nikaia-std/src/compiler/*.nika`, not `scripts/*.nika`. The Core line about fmt invites running it on any changed `.nika`.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not name the insertion point (`drive_launch` after green short checks, before `drive_land`), nor that the moved commit changes the sha that gets landed.
   - `knowledge: Scripts | --known prints its moved tests under "now passing, moved from tests/known/ into tests/:" and its closable issues under "issues:" as "#N: no known defect left names it"`.
6. **Traps the next builder will meet:**
   - Fact: Scripts | `scripts/drive.nika` is not in `nikaia fmt`'s style, so `nikaia fmt` on it rewrites about 1,000 lines; format only new code in a scratch copy.
   - Fact: Core | `test` is a reserved word in Nikaia (NK parse error), so it cannot name a parameter, a binding or a tuple pattern element.
   - Fact: Scripts | `git commit -q -m MSG -- PATHS` in a driver step commits only those paths and leaves another agent's staged files staged; new files need `git add -- PATHS` first.
7. **For the next builder in this work area:**
   - Fact: Scripts | `nikaia test --known` in `tests/compiler` took 23 s for 36 known tests on 2026-12-13 at a147442e8, so the driver runs it every block (`KNOWN timing` in `drive.log`).
   - Fact: Scripts | `drive.nika --known COMMAND` runs the known-defects step alone, and `tests/compiler/tests/drive_known.nika` tests it with a stub shell report.
