Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_check_mark.nika tests/compiler/tests/drive_check_mark.stdout docs/warnings.baseline
Commit: The check's merge builds the ledger tree into its own target, not into target/
Body: The red of 457610ee was a stale cache, not the sources: the check's merge (drive_check_suite) built target/check-tree/target/ledger-tree with CARGO_TARGET_DIR=check-tree/target, so Cargo kept that older tree's nikaia-std as fresh and nikaia-compiler drew 199 errors (reproduced; dep-lib lists ledger-tree/crates/). The merge now builds into target/ledger-target, seeded with the branch's binary, and drive_check_at removes a target/fast already poisoned (the next check builds cold). Also three NK1308 over the census in drive.nika (red at HEAD too): the repin guards pin.txt's binary and its parent with drive_operand; census 13 -> 10.
Pushed: local 912ac9c3f5302dfe0b133c6a3c7612ab7bd34843
Tests: drive_ (51 passed); new case in drive_check_mark failed on the unfixed drive.nika (2 builds into the check's target, poisoned target kept); warnings green; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The driver's check for a lane's mark no longer builds the merged ledger tree into its own target, where it left a stale std that turned a later check red.
Issue: complete
Friction: none
Disk freed: none
Reviewed: 0263a2b7d0c4787fce070401296fdd0cb5539ada0e75e74248f098514dd48c5b
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
