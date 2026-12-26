Result: done
Files: crates/nikaia-compiler/src/check_narrow.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_narrow.rs
Commit: check_narrow: `bits + 1` in check_narrow_changed_in_place is bounded, so unproved.nika --check is current again
Body: 7a1fe32777 added one unproved overflow (nikaia-compiler/src 959 -> 960); the value read from `narrowed_reads` is now guarded where it arrives. No behaviour change: the bits sum to at most 255.
Pushed: local 059566489868fb245c04c141446328f6ff343611
Tests: unproved.nika --check current (overflow 959); tests/compiler --both-settings filters proved (103) and compound (7) green; clippy, fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none
Reviewed: 038d39f0319e11df40e626c5e8f6523faa82c043491363cbd0f67ff1a1ab1478
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
