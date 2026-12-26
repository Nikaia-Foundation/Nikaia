Result: done
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/lowered/buffers.rs tests/compiler/tests/a_return_inside_an_expression_hands_views_back.nika tests/compiler/tests/a_return_inside_an_expression_hands_views_back.stdout
Partial: crates/nikaia-compiler/src/lowered.rs
Commit: A return inside an expression hands views back as a return statement does
Part: #518
Changelog: `a ?? return made(k)` and a `match` arm that returns a call keep the call's text in the caller's keep; the call was written without that argument, which rustc refused (NK1343).
Reviewed: 5740f1db18c108bb1ec318790d97f4e561d5502a96884b9927d1cf7826d1aafc
Pushed: local 88cf8012d90550d96635ab120cb6a46b0e9c63ff
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
