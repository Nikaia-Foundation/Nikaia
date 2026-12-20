Result: done
Files: crates/nikaia/tests/common/nikaia_logic.rs
Commit: tests: the logic test helper writes Alethe through lg_alethe_of, as lg_alethe_write is gone
Body: the helper's alethe::write solves with the default budget, then exports the certificate with lg_alethe_of.
Pushed: local 2b979fced0809fe44eb9cd2e916e8ebd9a2bcb68
Tests: cargo test --test it logic_queries 15 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 7456ac970a76c982b2273dd56660866528a41f7af37473070386ad21c00ac020
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhd3qrQTQ4BjEHXdR5z
