Result: done
Body: Already fixed on develop by "A list bound from a text literal takes owned text (no NK1102); a catch whose handler leaves makes nothing owned" (e6d8f72be, Fixes #3294, 2026-12-05 20:40, an hour after the filing binary e9d6d76e0, which is its ancestor). Cause traced there: check_core_call_on_own_kept_as_a_view (check_core_call_on.nika, from #2990) refused a push/insert of owned text into a list whose items nobody declared (`let mut names = ["x"]`), which ADR-text-representation-v2 D4 builds as text of its own (check_core_call_on_listed_texts, #1303); the new check_core_call_on_undeclared_list returns early for such lists. Not the text_tiers.nika push/insert demotion the Found suspected. The pinning test already exists: tests/compiler/tests/a_list_literal_takes_text_pushed_later.nika, green, so nothing is committed.
Files: none
Commit: none
Pushed: none
Tests: `nikaia test --both-settings --filter a_list_literal_takes_text_pushed_later` in tests/compiler, ok on target/fast/nikaia (HEAD d032d088e); also ok on target/bins/e05ece0f8d33 and ae13bf06b5c3; prints its .stdout, no NK1102
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected text_tiers.nika push/insert demotion was not the cause; the NK1102 came from check_core_call_on_own_kept_as_a_view in check_core_call_on.nika (#2990), fixed under #3294 by e6d8f72be; I13: issue is a duplicate of #3294's fix, its test already pins it
Owner: none
Comment: #3294 the fix e6d8f72be also made tests/compiler/tests/a_list_literal_takes_text_pushed_later.nika green, which #3287 had reported red on e9d6d76e0
Friction: none
Disk freed: none; target/nikaia-project-tests 1.2G, / 7.9G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-07: accepted; duplicate, already fixed by e6d8f72be (#3294); issue closed.
