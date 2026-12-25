Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/text_tiers.rs tests/accepted/678_let_then_return.nika tests/accepted/703_code_type_two_views.nika tests/accepted/730_two_view_fn_field.nika tests/compiler/tests/text_view_read_before_rename.nika tests/compiler/tests/text_view_read_before_rename.stdout
Commit: A field read of a text parameter reads it, so a renamed parameter handed back stays lent
Body: text_tiers.nika field_kinds walked a field's base (`a` of `a.bytes`) as a naming use of `a`, not a read, so lent_parameters saw uses (2) > hand-backs (1) and stopped lending `a`, which then became `keep a` (contract `keeps = ["a"]`). field_kinds now sets read_here before walking its base, as method_kinds does for a receiver and the Index arm for a cut. The three tests/accepted programs now write `.bytes.len()`. `return a` beside `a.bytes` (no rename) was also inferred `keep a` before the fix but passed the checker; now it lowers `a: ref String ... from a` too.
Fixes: #4090
Tests: new tests/compiler/tests/text_view_read_before_rename (probe + scalars.count() + if shapes) passes --both-settings and fails on $NIKAIA_OLD (949dcdf5c) with NK2105 three times; it accepted_compiles:: ok; nikaia-compiler --lib text_tiers ok (0 tests); pre-push green (expectations 941 tests); second lower-std changed only lowered/text_tiers.rs; clippy not run (only one generated line of lowered Rust changed)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Fixed: reading a view of a text parameter (`a.bytes`, `a.scalars`) before renaming the parameter and handing it back no longer makes the function keep it (NK2105 at the caller); the parameter stays lent (ADR-views-v5 D5).
Issue: wrong I7: the cause was neither the rename rule in check_core_stmt.nika nor keeps.nika but the text-tier walk (text_tiers.nika field_kinds counting `a.bytes` as a use of `a`), shown by the lowered contract (`keep a` with the field read, `a: ref String ... from a` without it)
Owner: none
Comment: #1608 #4090's fix is in: the three tests/accepted programs (678_let_then_return, 703_code_type_two_views, 730_two_view_fn_field) now use `.bytes.len()`, so NK1383 can become an error.
Friction: crates/nikaia-compiler/src/text_tiers.nika at HEAD is not in `nikaia fmt` style (fmt rewrites 249 lines, last touched by d6e9a1c60 "Warn with NK1383 on len() on text"); I left it unformatted and committed only my 4 lines.
Disk freed: none (target/nikaia-project-tests 575M, / 46G free, no new cache entry over 100 MB)
Reviewed: 7a2e926d8c9b913b40abaedea51b46f261e0e44a787d034f0c795593df132e53
Pushed: local ca0932841c48658856a2781bb5611a6ff3f6fc4b
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
