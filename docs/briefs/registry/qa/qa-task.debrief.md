Result: done
Tests: after a fresh build of HEAD, `drive_killed_beside` passed with both settings (1 passed, 0 failed), and `nikaia run scripts/unproved.nika -- --check` run on its own exited 0 with all three packages `current`.
Gate: green
Deviation: nothing was changed or committed, because `7a30493ab7` already fixes the red step; only the failing check and the test of that fix were rerun, not pre-push or the driver's other short checks.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #5079, `nikaia check` of `crates/nikaia-compiler/src` was OOM-killed beside the other check steps (anon-rss 3595460 kB in `dmesg`, peak 3821516 KiB); `7a30493ab7` reruns it alone but does not lower its memory use.
Friction: the input still showed a red from a check run before its fix was committed, so the cause had to be matched to that fix by commit order and timestamps.
Fact: Core | `nikaia check failed (exit -1, peak N KiB)` from `scripts/unproved.nika` means a signal ended the check, on 2026-12-27 the kernel's OOM kill at about 3.8 GB (`dmesg`), and since `7a30493ab7` the driver reruns that step alone.
