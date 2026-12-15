Result: done
Files: crates/nikaia-compiler/src/type_rules.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/type_rules.rs tests/compiler/tests/a_sized_iterators_next_ends_only_at_length_none.stderr tests/compiler/tests/a_sized_iterators_next_leaves_its_length_one_less.stderr tests/compiler/tests/a_sized_iterator_proves_its_three_claims.stderr tests/compiler/tests/a_sized_iterator_proves_a_computed_optional.stderr
Commit: type rules: a proved sized iterator leaves no unused entry length
Fixes: #3870
Changelog: A `sized` iterator whose claims are all proved no longer draws rustc's unused-variable warning for its entry length.
Reviewed: f69b469cbfb7f3c51bda23c768eee875d71d3ba459de910cb310fb3df742e96b
Pushed: local 4ef8495844457401a85d687666a01b33387691d2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
