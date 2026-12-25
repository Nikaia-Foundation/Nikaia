Result: done
Files: crates/nikaia/tests/it/project.rs
Commit: tests: the second-project std test builds in a cache of its own, so no other test's build prunes what it compares
Body: The short checks run the suite under a 2 GiB cache limit; a build of another test pruned a std entry between this test's two builds. The assertions are unchanged.
Fixes:
Pushed: local e2e17deb017dd55c46cbc9ffde3d0222912f89e1
Tests: unproved --check current (index 972, overflow 968); tests/compiler --filter grammar/dsl 174 passed; project::a_second_project_links passes; clippy and pre-push green.
Gate: green
Deviation: the pruning failure was not reproduced on demand (the test passed alone before the change); the cause is read from the log: the file was gone, not rewritten.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: nikaia.unproved holds `project_check.nika overflow 31` while the unchanged file measures 35 (set by 58f838059a; develop has 35); totals are within the ledger, so it fails nothing but shows up in every `grew:` listing; left as it is.
Disk freed: none
Reviewed: 317a60e9ead8ee8502d565b93d021c7c912bc2bc13197689593427027a25657c
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
