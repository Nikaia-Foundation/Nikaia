Result: partial
Files: crates/nikaia-std/src/search.rs crates/nikaia-std/src/text_pos.rs crates/nikaia-std/std.contracts tests/compiler/tests/text_cursor_until_walks_rows.nika tests/compiler/tests/text_cursor_until_walks_rows.stdout
Commit: A scanner keeps its place in a text::Cursor: until, rest, at, go, text (ADR-374 D6)
Part: #743
Changelog: text::Cursor(t) holds a text and a position in it: c.until(needle) hands out the text up to the next needle and moves past it, c.rest(), c.at(), c.go(p), c.text() (ADR-374 D6).
Reviewed: 5dd9e496e09945031241573ecf3f329237c2d3701e1ddb9eb53458b0f9d0bf52
Pushed: local a2427536d5a4bb048e025475c90fcfe4f59e25e1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
