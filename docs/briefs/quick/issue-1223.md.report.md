Result: done
Files: crates/nikaia-compiler/src/check_keep_marks.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_keep_marks.rs tests/compiler/tests/a_literal_chosen_by_if_goes_into_an_optional_string.nika tests/compiler/tests/a_literal_chosen_by_if_goes_into_an_optional_string.stdout tests/compiler/tests/an_impl_marking_self_otherwise_than_its_trait_is_refused.nika tests/compiler/tests/an_impl_marking_self_otherwise_than_its_trait_is_refused.stderr
Commit: A literal chosen by `if` for a `String?` is pinned by a test; NK2302's help is a plain `if` again
Body: The lowering was already right at HEAD (the `let` is bound as `String`), so item 1 is the test alone; which commit fixed it was not found in the last 400 subjects. The test covers the issue's probe and its neighbours: a `let` from `if` or `match`, into a function, a method, a struct field, inside a loop, passed inline, and read again after the call. The f-string workaround is out of check_keep_marks.nika; the two f-strings for a parameter stay, since they hold its name. The help for `self`, which no test covered, has one in both directions; its text is unchanged.
Fixes: #1223
Tests: both new tests and an_impl_marking_keep_otherwise_than_its_trait_is_refused pass with --both-settings; build, lower-std twice with a rebuild between, cargo fmt, clippy and pre-push green (expectations: 1011 tests). Fails-before: not shown, the probe and all its shapes already pass on $NIKAIA_OLD (HEAD a9ef17c008), and the NK2302 help is the same there.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: `nikaia test --bless` does not write the `.stderr` of a refused program, so it was written from `nikaia check` output with the path replaced; the run before this one was killed during its first probe and build and left nothing.
Disk freed: none; target/nikaia-project-tests 7.5G, 17G free on /; new entries over 100 MB: rust-library-splice (2 x 910 MB), rust-library-user (2 x 951 MB)
Reviewed: e1eedbd2a650be6b394371f1e43b67618b257444bc446b0aeba6cb36825cb225
Pushed: local 71c4d23245f38739e0636b76756bec15c177b7ad
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
