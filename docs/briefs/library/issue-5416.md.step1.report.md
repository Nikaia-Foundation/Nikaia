Result: partial
Files: tests/compiler/tests/known/a_pub_struct_lends_one_of_its_two_maps_from_a_branch.nika tests/compiler/tests/known/a_pub_struct_lends_one_of_its_two_maps_from_a_branch.stdout
Commit: Known defect: a pub struct with two maps of one type lends one of them from a branch
Body: Both forms of the issue, the `if` in a method and the `match` in a free function, stop at NK1343 today; ADR-010 D9 says the arms of one `if` or `match` are one map.
Part: #5416
Tests: fails on the unfixed compiler (NK1343 at both)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: none
Reviewed: ba42a9e94f1d682ccaa1253e1357b0069bed83d456a6613164840fc64f64ab3a
Pushed: local a6b6e52a76becf93cba2031931d340199784c1dc
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
