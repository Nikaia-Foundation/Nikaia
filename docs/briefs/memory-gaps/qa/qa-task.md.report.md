Result: done
Files: crates/nikaia/tests/it/function_types.rs crates/nikaia/tests/it/result_source.rs tests/compiler/tests/a_literal_pushed_under_a_view_is_lent.nika tests/compiler/tests/a_literal_pushed_under_a_view_is_lent.stdout
Commit: Tests follow the lambda that runs in place and the literal a list of views lends
Body: 89e230ae: spec baselines, 08e95aff21 (check --reuse) added a block at 30-nikaia-tooling.md #3. b5c233ac: eede7019d9 (#4870) runs an only-called typed lambda in place, so the D5 test now returns the `let`; c3e00d98d3 lends a literal pushed into a list of views, so the NK2305 test pushes an owned String and a new program pins the literal case. unproved --check: OOM kill of `nikaia` at 22:13 (dmesg), no code change; rerun alone at 1ff466aa is current for crates/nikaia-compiler/src.
Fixes: none
Pushed: local b5c233ac1f722cdd657ce91f1ffa1c1272eca73e
Tests: it specification:: function_types:: result_source:: 73 passed (in target/check-tree, restored after); a_literal_pushed_under 1 passed; unproved --check compiler/src current (index 956, overflow 955, division 3); pre-push green
Gate: green
Deviation: ran the tests in target/check-tree and with target/bins/1ff466aab0f3 because the #5140 builder's uncommitted compiler edits were in the checkout; clippy and fails-before not rerun; docs/briefs/memory-gaps/qa-input.txt read in part
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: the check for the mark was OOM-killed beside a running builder, and `unproved.nika` then printed an empty "nikaia check failed:" with no exit status or signal; QA was started while the #5140 builder still ran in the same checkout; drive.log also shows an unmerged origin/develop (conflicts in check_handed.nika and others) and an ESCALATE file, neither touched
Disk freed: none
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDucKZYQzVaLZRap4Fo
