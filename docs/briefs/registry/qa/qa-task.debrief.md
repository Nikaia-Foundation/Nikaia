**(1) Cost:** the red log line was cut to `nikaia check failed:` with no status, so I rebuilt, ran the check by hand, ran the ratchet and read `drive.log` to find out which tree had been checked. Run time was about 2 min for the check and 79 s for the ratchet.

**(2) Lookups:** the fields of `process::Output` (`code`, `max_rss_kib`), how `unproved.nika` builds that message, and that `check.log` (02:47) predates the container restart (about 03:21).

**(3) Checks:** the ratchet on the compiler package, the `unproved_ratchet` test, warnings, pre-push and the peak-memory run were useful. The bare `nikaia check` added little, because the `--package` ratchet run answers the same question. I did not rerun the std or runtime packages (current in the red log).

**(4) One change:** have `qa-input.txt` state the checked commit's time, the failed child's exit status, and what ran beside it.

**(5) Issue:** `rules-gap`: the input lacked the child's exit status and stderr length, and `drive.log` logs the red after later commits, so it reads as newer than the tree it judged.

**(6)**
Fact: Core | `process::Output.code` is -1 when a signal ended the child, which can leave stderr empty, so print `code` when reporting a failed child (75215b6c, 2026-12-27).

**(7)**
Fact: CI and caches | `target/fast/nikaia run scripts/unproved.nika -- --check --package crates/nikaia-compiler/src` took 79 s on an otherwise idle 4-core machine: index 870, overflow 909, division 3, current (2026-12-27, 8841bb856d).
Fact: CI and caches | `nikaia check assets.nika --unproved-checks=error` in `crates/nikaia-compiler/src` peaks at 2912 MB resident (15 GB machine, no swap; 2026-12-27, 8841bb856d).
