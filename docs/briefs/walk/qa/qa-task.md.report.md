Result: done
Files: scripts/drive.nika tests/compiler/tests/drive_check_mark.nika tests/compiler/tests/drive_check_mark.stdout
Commit: The check reads its own tree's std, not the one an inherited NIKAIA_SYSROOT names
Body: The check's suite.sh unsets NIKAIA_SYSROOT: inherited, it had the check tree's compiler read the lane checkout's crates/, so examples/crate-ledger saw crc32c twice (shipped_ledger test and ledgers --check red). The driver's merge and relower `lower-std` calls name their tree with --sysroot crates, since the variable also says where lower-std writes.
Pushed: local 21210e4f17b0f02e6e395da804ad61b6ffacfc1b
Tests: drive_check_mark fails on HEAD's drive.nika (both new lines), 9 drive_check/merge/relower/ledgers tests pass; crate-ledger `build --locked` in target/check-tree collides with the variable set and builds with it unset; pre-push green.
Gate: green
Deviation: the `it` test and `ledgers --check` were not rerun whole; the failing step was reproduced by the crate-ledger build.
Found: none
Needs: none
Changelog: The driver's check for the mark reads the std of the tree it checks, not of the lane's checkout.
Issue: complete
Friction: docs/specification/adr/adr-check-walk-v1.md is modified and uncommitted in the shared checkout; not mine, left as is.
Disk freed: none
Reviewed: 76a023a57419769399b459f96d3079116b0ebef37b2b3d91a34b74c04c54f2c6
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
