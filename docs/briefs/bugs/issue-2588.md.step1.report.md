Result: done
Files: crates/nikaia-std/src/index.rs tests/compiler/tests/a_coalesce_of_a_pattern_bound_view_with_a_view_fallback.nika tests/compiler/tests/a_coalesce_of_a_pattern_bound_view_with_a_view_fallback.stdout
Commit: A view of an optional value bound by a pattern, coalesced with a view (`b ?? a`), lowers to a view of either side
Body: `let o: ref B = b ?? a`, `b` bound by a pattern over a `ref` value, lowered to `index::or(&Option<B>, || a.into())`, which only the `Copy` impl took: rustc refused it (NK1343) for a `B` that does not copy. `Or<&T> for &Option<T>` answers the view. Found in #2588's run (`else_branch ?? then_branch` over a matched `Expr::If`).
Part: #2588
Changelog: none
Tests: a_coalesce_of_a_pattern_bound_view_with_a_view_fallback new, failed on the unfixed tree (old binary, HEAD sysroot), green --both-settings; cargo test -p nikaia-std --lib index:: green
Gate: green
Reviewed: 7c39bb6661c8df9bb6d79d7fe68c148c184d584d12e66fb73d92ba4f56e1d3a0
Pushed: local e062f4225bd78e114930db38d82cb4f3e4aca90a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
