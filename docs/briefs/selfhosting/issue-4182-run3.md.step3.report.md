Result: partial
Files: crates/nikaia/src/parsed.nika crates/nikaia/src/lowered/parsed.rs crates/nikaia/src/lowered.rs crates/nikaia/src/parser/mod.rs crates/nikaia/src/emit/mod.rs crates/nikaia/src/lib.rs
Commit: Parsed as a Nikaia record in crates/nikaia/src/parsed.nika (#4182 item 3)
Body: The record and its readers (bounds_beside, span_of, kept_function_text, cached_holes, cached_kept_calls, text, unaliased) are Nikaia; the Mutex fields are Locked[...] and the bounds cache a lock::Once; parser/mod.rs keeps hole, read_expression, kept_function_call, with_items, growing, keeping (they need the interner's intern side std.contracts lacks) and builds the record. Net Rust in crates/nikaia/src -150 lines.
Part: #4182
Reviewed: 03664b44ef0320f29ed48c448a04398d4f7b8ba2b6bd5efad9942f657b88cc95
Pushed: local cb88379c9e323ca74e0735318206b53baddbcfd3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
