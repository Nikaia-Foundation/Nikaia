Result: done
Files: crates/nikaia-compiler/src/toml.nika crates/nikaia-compiler/src/lowered/toml.rs crates/nikaia-compiler/src/lowered.rs
Commit: toml test: a field given twice is refused at the second key (line 3)
Body: the in-file test toml_refuses_what_the_struct_does_not_say still expected the table's end (line 6) after the members change in b65e7672a.
Pushed: local 5d1906730c7bb251465a2919b07e489e2024ab43
Tests: nikaia test --std
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none
Reviewed: dbcc855ecece8928844c68e2ede3410f256ee3a05982f071be155b7a8e6b3c35
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
