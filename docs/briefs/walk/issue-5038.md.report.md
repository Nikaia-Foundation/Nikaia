Result: done
Files: crates/nikaia/src/parser/mod.rs tests/compiler/tests/check_walk.stdout tests/compiler/tests/the_lambda_after_async_has_its_own_place.nika tests/compiler/tests/the_lambda_after_async_has_its_own_place.stdout tests/compiler/tests/known/the_lambda_after_async_has_its_own_place.nika tests/compiler/tests/known/the_lambda_after_async_has_its_own_place.stdout
Commit: The lambda after `async`, and the block of `async(on: s) { … }`, has its own place in the span table
Body: `rule trailing_lambda` puts its span on the node it makes, as `rule expr` does (the suspected cause, confirmed by the probe: 34 to 48). The block of `async(on: s) { … }` had the same gap in its own arm of `async_expr` and is read by the new rule `async_block_task`. Existing Rust (the grammar block of the parser) changed in place. The known defect moved into `tests/` by `nikaia test --known`; `check_walk.stdout` recorded the wrong place and is blessed.
Fixes: #5038
Pushed: local 89d3ef38b87dcf606635bbe84a5325b1e0754501
Tests: the_lambda_after_async_has_its_own_place failed on the unfixed compiler and passes now under both settings; check_walk; pre-push green with expectations (1090 tests); it parser/expr_ids/async/lambda/trailing filters 121 passed; clippy green; lower-std changed no file
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `nikaia check --walk` gives the lambda after `async`, and the block of `async(on: s) { … }`, its own place in the file instead of the whole statement's
Issue: complete
Friction: none
Disk freed: none
Reviewed: b8c898d39270c2f7135f5e9f2aa80c867385105bbdd98308170f11fbf03f6ec8
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx3YvXsuJ1jVZUtGFE
