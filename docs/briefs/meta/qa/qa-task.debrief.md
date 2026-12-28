Result: done
Tests: `nikaia test --both-settings --project tests/compiler --filter publish_reads_a_manifest_with_other_tables` gave 1 passed, 0 failed; the driver's short checks were not rerun.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Fact: Core | A `publish_*` test failing with `no such file or directory: ssh-keygen` means the machine lacks `openssh-client` (installed here 2026-12-27 21:00:47 UTC, after which the test passed on dadc2b89b7); I found no setup step in the repository that installs it.
