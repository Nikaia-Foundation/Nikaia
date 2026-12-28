Result: done
Tests: at HEAD 4f880708, `cargo test --profile fast -p nikaia --test it -- range_spelling::` gave 6 passed, 0 failed; `nikaia run scripts/unproved.nika -- --check` exited 0 with all three censuses `current`; the rest of the suite was not rerun.
Gate: green
Deviation: nothing was committed, because `range_spelling` was already fixed by 5a1ea8f128 and `unproved` passes when run alone.
Found: a check killed for memory is reported with no reason: `crates/nikaia-compiler/src: nikaia check failed:` (scripts/unproved.nika prints only `out.stderr.trim()`, which was empty).
Found: the check for the mark runs out of memory with its steps in parallel: `Memory cgroup out of memory: Killed process 31932 (nikaia)` and `Killed process 776 (clippy-driver)`; only clippy was run again alone.
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the `unproved` failure had an empty message, so its cause had to come from the kernel log.
Pushed: none

> Both red steps now pass at HEAD (`4f880708`), so I changed and committed nothing.
> 
> - **`range_spelling`:** this was a real failure in the checked commit `5e712d43`. A test program had `for i in 1..2`. It is already fixed by `5a1ea8f128` ("A test program's range head is written with `..<`"), and the six `range_spelling::` tests pass. It was the only failure in that `cargo test --test it` run (2815 passed, 1 failed).
> - **`unproved.nika -- --check`:** I found no code defect. The kernel log shows a `nikaia` process (2.9 GB) killed for lack of memory, at a time that matches the check of `crates/nikaia-compiler/src`. Run on its own now, the check passes and all three censuses are `current`.
> 
> I didn't rerun the rest of the suite; the driver runs its checks again.
> 
> **This can recur.** In the check for the mark, `unproved` runs alongside other heavy steps, and `clippy-driver` (4.4 GB) was also killed in that run. The driver reran `clippy` alone, but not `unproved`, so it may need the same rerun or a place outside the parallel group.
> 
> **Also broken:** a killed check gives no reason. `scripts/unproved.nika` prints only stderr, which was empty, so the log just says `nikaia check failed:`:
> 
> ```
> if !out.ok && census.total[0] + ... + census.total[3] == 0 {
>     println(f"{dir}: nikaia check failed: {out.stderr.trim()}")
> ```
> 
> Printing the exit status or signal there would show a memory kill straight away.
