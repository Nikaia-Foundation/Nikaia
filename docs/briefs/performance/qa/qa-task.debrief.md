**(1) Cost:** nothing large. About a dozen turns, and the longest wait was the 2-minute standalone clippy run.

**(2) Looked up:** the kernel log for the OOM kill, the check order in `scripts/drive.nika`, and that `drive_check_judge` already treats SIGKILL as incomplete. The input's log tail held no hint that the kill was memory.

**(3) Checks:** one `cargo clippy --all-targets -- -D warnings`, none wasted. I didn't run pre-push, since nothing changed.

**(4) Best change:** the QA template should say that a failed step ending in `signal: 9, SIGKILL` is first checked with `dmesg` and rerun alone before any commit is suspected.

**(5) Issue lacked:** `knowledge: CI and caches | A short check that ends in "signal: 9, SIGKILL" is usually the memory cgroup, shown by dmesg, not a fault in a commit.`

**(6)**
Fact: Core | A check step red with `signal: 9, SIGKILL` and no compile error is an out-of-memory kill: read `dmesg` and rerun that step alone before looking for a bad commit.

**(7)**
Fact: CI and caches | `cargo clippy --all-targets -- -D warnings` run alone took 2 min and peaked at 4.8 GB in all (2026-12-25, f4178190).
Fact: CI and caches | With clippy beside `ledgers.nika -- --check`, two `clippy-driver`s (about 4.2 GB each) and a `nikaia` (3.9 GB, suspected the ledger check) exceeded the 15 GB, no-swap machine (2026-12-25, f4178190).
