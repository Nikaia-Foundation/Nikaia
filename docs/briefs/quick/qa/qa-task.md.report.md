Result: done
Files: tests/compiler/tests/a_struct_takes_a_name_the_rust_below_uses.nika
Commit: Test: the Rust-names test loops with 0..<3, the exclusive range spelling
Body: The test added by the Rust-names commit (1b25d58587) wrote for k in 0..2, which range_spelling refuses as a range left on the old meaning; 0..<3 runs the same three turns, so its .stdout is unchanged.
Pushed: local d47d830073128c4c629d2db174e65d309edfe349
Tests: range_spelling:: and the a_struct_takes_a_name program (--both-settings) pass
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
Reviewed: e87c9ecb6832af8199240fff08d8a682b9c73a7eccf7f32ca678ac340a91c6d1
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
