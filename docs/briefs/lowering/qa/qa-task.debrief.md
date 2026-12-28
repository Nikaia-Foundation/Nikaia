Result: done
Tests: `drive_killed_beside` passed with `--both-settings`; `ledgers.nika -- --check` run alone at 1c2e97e2d8 exited 0 with all 34 ledgers current; the fails-before run on the old script was not done.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: `ledgers.nika` reports a killed build only as `Killed`, so the cause had to be matched from `dmesg` timestamps against the check's time window.
Fact: CI and caches | `drive.nika`'s merge check reserves 3 GB for the ledger step, which builds two directories at once with about 2 GB per `nikaia` process, so kernel kills can recur (2026-12-28, 162d2bce83).
