Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs
Commit: The list's source is filed under a guard that bounds its name
Body: The short checks' `unproved.nika --check` was red: compiler index 973 against a ledger of 972. 97d491de68 added a `names[0]` under `if own`, where the walk does not see that `own` implies one name; the guard now says `names.len() == 1`. No change of behaviour.
Pushed: local 506e96b7d48727611c8b60497674ca769d73292b
Tests: unproved.nika --check current (index 972); tests/compiler filters viewed (15) and keep (331) green; lower-std, cargo fmt, clippy and pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Friction: none
Disk freed: none; cache 3.3G, 27G free
Reviewed: a547a9a941948b64490dde2884ca668936662c31412ae3ab42f04e0f22b06d7c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
