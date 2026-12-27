Result: done
Tests: on HEAD 84cbb7d30d after freeing disk, `ledgers.nika -- --check` exit 0, `perfgate.nika -- --only` (the six red entries) green, `cargo clippy --all-targets -- -D warnings` exit 0, `unproved.nika -- --check` current, `warnings.nika` green
Gate: green
Deviation: no fix and no commit, because the red steps came from a full disk; I also ran `drive.nika -- --cleanup` and deleted `target/check-tree/target/check-tree/target` (about 5.6 GB, no process using it)
Found: a full disk during a build is reported as a compiler bug: "error[NK1343]: internal compiler error" with "rustc output: failed to write to `…/full.rmeta`: No space left on device (os error 28)" and "This is a bug in Nikaia, not in your program"
Found: perf baselines are out of date: "Perf: stale check.chain check.project check.project.all (more than 10 % under the baseline: re-record them)"
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the disk filling up, since the red steps had to be rerun after finding space to free
Fact: Core | A short check that is red in several unrelated steps may be a full disk: search the logs for "No space left on device" before reading code, since a build then reports it as NK1343 (2026-12-27, 84cbb7d30d).
