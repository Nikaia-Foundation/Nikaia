Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_stream_grammar_over_stdin_compares_an_i64_item.nika tests/compiler/tests/a_stream_grammar_over_stdin_compares_an_i64_item.stdin tests/compiler/tests/a_stream_grammar_over_stdin_compares_an_i64_item.stdout
Commit: A number a @stream entry over an io::Stream hands is read out of the engine's reference, so comparing it builds
Body: The reader's `parse_<rule>_reader_each` hands `&T`; the checker set `copied_loop_bindings` (which writes `let v = *v;`) only for `lent` loops, and a loop over an `io::Stream` is `read`, not `lent` (check_core_stmt.nika, the `copied` rule in the `for` frame). The rule now takes `read` too. Structs, tuples, options and text items already worked (field access, `??` and `==` auto-deref); `i64`, `u8`, `bool` items failed and now print the expected result.
Fixes: #4280
Tests: new tests/compiler a_stream_grammar_over_stdin_compares_an_i64_item (`<`, `==`, `2 < v` over stdin) fails on $NIKAIA_OLD with NK1343 mismatched types, passes now; `nikaia test --filter stream` 62 passed; probe matrix over stdin (i64 `<`/`==`, u8, bool, i64?, tuple, struct, String) all print 1; pre-push green (expectations 974); clippy not run (only lowered output changed by one condition)
Gate: green
Deviation: item 1's known test was not in the tree; it went straight into tests/compiler/tests/ with the fix, so `nikaia test --known` had nothing to move
Found: none
Needs: none
Changelog: Fixed: a loop over a `@stream` grammar entry reading an `io::Stream` can compare its number, byte or `bool` items (`v < 2`) instead of stopping at an internal compiler error.
Issue: wrong I7: the cause was not in emit_grammar.nika or emit_core_leaves.nika but in the checker's `copied` rule (check_core_stmt.nika), which skipped `read` stream loops; broke I5: the known test said to be filed with the issue was absent
Friction: none
Disk freed: none (nikaia-project-tests 1.6G, disk 36G free)
Reviewed: b5e0202c56c37224f199971cc6a3ba5c462617054c6e125fecd72b023b9f3a72
Pushed: local 25a04a8b1ae896fe68e6d1121bd051c29f3af701
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhf7BpkQqdgexnBTF1S
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
