Result: done
Files: crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered.rs
Commit: emit_expr_written: a method call is dispatched from a small frame, so a long method chain fits the default stack
Body: check_deep_nesting::a_method_chain overflowed the 8 MB stack: the emitter used about 7.8 KB per `.abs()` link (emit_expr_written alone 2.3 KB), 1000 links sat at the limit (980 passed) and the batch's codegen drift tipped it. emit_expr_written now only handles the lent prefix and the MethodCall arm and hands every other node to emit_expr_written_other (the old match), so the big frame is not on the chain's path. Limit now about 1400 links.
Pushed: local a3d4c5c46bdb7ddd83093e9e4e9e5967deca4e6b
Tests: cargo test --profile fast -p nikaia --test it -- check_deep_nesting: 4 passed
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
Reviewed: 937dee80e4afd773c1044ad04f1fb2be16fc30783bd3a5595ce36c688fdbee76
Attribution:
Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
