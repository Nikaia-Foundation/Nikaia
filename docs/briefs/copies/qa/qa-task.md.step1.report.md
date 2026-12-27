Result: done
Files: tests/compiler/tests/a_copy_handed_back_and_its_argument_read_again_is_warned.nika
Commit: A copies test writes its three turns as `0..<3`, as the range-spelling guard asks
Body: `0..2` meant the inclusive range; `0..<3` is the same three turns in the spelling the guard accepts.
Changelog: none
Reviewed: e02010f09b5431a74827c847c2f959e57edc9f2b75c54363a6b70ce8775ccf3f
Pushed: local 5e17284b94acff00d579a0b0adbe3a063efd1f89
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDszPZR54iygcv7nMH6
