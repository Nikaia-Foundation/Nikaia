1. **Most cost:** `nikaia fmt scripts/drive.nika` reformatted the whole script (744 lines). I restored it from `git show HEAD` and put my edit back, which took two turns. An NK2105 on reused `String` arguments in the new test cost one test round.
2. **Looked up:** whether `drive.nika` already had a hook that reads standard input (none for `drive_blocked_on`), and an existing test that uses one (`drive_close_fixed.nika`). The brief could have named that test as the pattern.
3. **Checks run:** the new test, then once with the fix taken out (it failed there), the six drive tests that use `Needs:` lines, and `pre-push`. None were wasted. No build or `lower-std` was needed, since only a script changed.
4. **One change:** a Core line saying that `scripts/*.nika` are not in fmt's style, so you should never run `nikaia fmt` on them, only on new test files.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not say whether `owner decision` lines count the same as `supervisor decision` lines. #2646's report suggests they do.
   - Otherwise complete: the traced cause, the probe and the expected result were all right.
6. Fact: Core | `nikaia fmt scripts/drive.nika` (or any `scripts/*.nika`) rewrites the whole file, because scripts are not in fmt's style; format only new test files, and check `git diff --stat` after any `fmt`.
   Fact: Scripts | Call the `drive.nika` hook that reads a report on standard input, `--blocked-on [--handled]`, to test which issues a report holds its issue on (`tests/compiler/tests/drive_blocked_on.nika`, 2026-12-13, dc0d523f).
   Fact: Probes | In a test, a `String` passed to a helper `fn` is moved, so pass `repo.clone()` on each repeated call, or the test stops at NK2105.
7. Fact: Scripts | Which issues a report holds its issue on is decided in `drive_blocked_on` and `drive_report_waits` in `scripts/drive.nika`; the tests that cover them are `drive_queue_waits`, `drive_wake`, `drive_wip`, `found_collected` and `drive_blocked_on` (all green, 2026-12-13, dc0d523f).
