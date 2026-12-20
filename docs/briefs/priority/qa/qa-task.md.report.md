Result: done
Files: tests/compiler/tests/an_unchanged_build_starts_no_cargo.stdout tests/compiler/tests/project_fresh_roots.stdout
Commit: tests: a first build starts Cargo twice, the `cargo tree` of std's dependencies (ADR-002 D7) and the build; re-record the two Cargo counts
Body: 5c7fb99d4 made a cold build run `cargo tree` before `cargo build`; the two tests count Cargo starts and expected 1. The repeat counts (0) are unchanged. drive_cleanup and target_has_answers_each_named_level_at_build_time timed out at 300 s under load and pass alone.
Pushed: local 366dc647ade4b1982224cb43680808430f07e6eb
Tests: project_fresh_roots, an_unchanged_build_starts_no_cargo, drive_cleanup, target_has_answers_each_named_level_at_build_time ok
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 2523ac65d1d835ed78a7c0e5babe7b3cebec127d263b2208ea668f3adab4bc2f
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
