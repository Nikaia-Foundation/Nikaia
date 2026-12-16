Result: done
Files: tests/specification/EXPECTED.txt
Commit: Regenerate tests/specification/EXPECTED.txt: 30-nikaia-tooling.md #25 no longer draws NK1135 (fs::Mapped is a type)
Body: the block using fs::Mapped lost NK1135 after 9ee9d57ee; only that line changed.
Pushed: local b2569627f364d8c65449503d65bff2aace948480
Tests: cargo run --example specification diff = that one line; it test the_specifications_programs_are_the_ones_in_expected_txt not rerun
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
Reviewed: 7847bdb658d8e2feb1f2683a898a0e393008403387e02e561c85b070c76370a2
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
