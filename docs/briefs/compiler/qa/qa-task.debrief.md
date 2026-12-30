Result: done
Tests: `cargo test --profile fast -p nikaia --test it -- result_source::` on fd60647aa1 gave 43 passed, 0 failed, including the two tests that were red; the full suite was not rerun
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: the input was from checks on 3a4fdf09 while the fix, fd60647aa1, was already on HEAD, and I learned that only from the driver's log
Fact: qa-task | Before repairing a red short check, compare the commit in the `SUITE <sha> red` line of `drive.log` with `HEAD`, since a later commit may already hold the fix (2026-12-30, fd60647aa1).
