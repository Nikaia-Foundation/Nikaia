Result: done
Files: tests/compiler/tests/a_tuple_type_written_over_lines_ends_in_a_comma.nika tests/compiler/tests/a_tuple_type_written_over_lines_ends_in_a_comma.stdout
Partial: crates/nikaia/src/parser/mod.rs
Commit: A tuple type may end in a comma, as nikaia fmt writes one over lines
Body: `nikaia fmt` writes a multi-line tuple type with a trailing comma (`Vec[(\n bool,\n Type?,\n )]`), and the parser refused it ("Expected type here, but found `)`"), so fmt refused to format such a file. The tuple-type rule now takes an optional `,` before `)`; `(T,)` stays `T`, as `(T)` is. Met while building the fix for #2950 (tree_build.nika's `lambda`). Rust: one token in the parser's grammar block.
Part: #2950
Tests: a_tuple_type_written_over_lines_ends_in_a_comma (fails on the unfixed compiler: parse error at 8:5)
Gate: green
Changelog: A tuple type written over several lines may end in a comma, as `nikaia fmt` writes it.
Reviewed: e5f955cb4da3d6578c46f88504f43feb717fc2ed7b972bb23a0fec543d8364e3
Pushed: local 64bd6955d186c549a4c169450e5061ef1e8ee39b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
