Result: done
Tests: `unproved.nika --check --package crates/nikaia-compiler/src` was current and green; `unproved_ratchet` with `--both-settings` passed 1/1; `drive_check*` and `drive_merge_check` passed 6/6; the full `unproved.nika --check` was not re-run, and both `std` packages were current in the driver's log
Gate: green
Deviation: added `NIKAIA_UNPROVED_CHECKER` to `scripts/unproved.nika` so a test can stand in a checker that gets killed; the new test case was not seen failing on the old script, and no test exercises the driver's rerun itself
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the red step's log said only `crates/nikaia-compiler/src: nikaia check failed:`, so finding the cause took a re-run of the check and a read of the kernel log
Pushed: local 6b08f51e1a0f21729ac8adf3b48d5ece2af38072
Commit: unproved: a check a signal ends is no verdict, and the driver runs the step again alone
Files: scripts/drive.nika scripts/unproved.nika tests/compiler/tests/unproved_ratchet_fails_when_a_count_grows.nika tests/compiler/tests/unproved_ratchet_fails_when_a_count_grows.stdout

> The red check was not caused by a commit in the batch: it was almost certainly the kernel killing the compiler check for lack of memory. I fixed the reporting so this no longer counts as red, committed locally as `6b08f51e1a` and not pushed.
> 
> **Evidence**
> - On the current checkout the compiler package passes: `index 843, overflow 887, division 3, pub-field 0: current`. The log shows both `std` packages current in the failed run too.
> - The failed run printed `nikaia check failed:` with nothing after it, so the check died without saying anything.
> - The kernel log shows a `nikaia` process using 3.5 GB killed for lack of memory at 06:45 UTC, and `check.log` was written at 06:55. I infer that process was the compiler check; the log doesn't name its command.
> 
> **The defect**
> The driver runs a killed step again on its own, but only if the output says `signal: 9, SIGKILL`. `scripts/unproved.nika` never said that, so the kill was counted as a real failure. A check killed partway through its output could also have reported counts that were too low and passed as `current`.
> 
> **The fix**
> - `unproved.nika` now reports a signal-ended check as having no verdict, whatever it had counted up to then.
> - `drive.nika` treats that message like a SIGKILL: it runs the step again alone, and the check is marked incomplete rather than red.
> - I added `NIKAIA_UNPROVED_CHECKER`, which swaps in another checker, so the test can use one that kills itself.
> 
> **Checks**
> The extended ratchet test passes in both settings, the `drive_check*` and `drive_merge_check` tests pass, and the pre-push checks are green. No test exercises the driver's rerun itself. I didn't see the new test fail on the old script, which has no way to swap in the checker.
> 
> `std::process` doesn't say which signal ended a child, so a crash such as a stack overflow is also run once more. If it fails the same way again, it shows up then.
