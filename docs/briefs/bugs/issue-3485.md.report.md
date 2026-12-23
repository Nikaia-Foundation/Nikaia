Result: done
Files: crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/lowered/check_core_pilot.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_stream_grammar_with_positions_reads_bytes_that_are_not_utf8.nika tests/compiler/tests/a_stream_grammar_with_positions_reads_bytes_that_are_not_utf8.stdout tests/compiler/tests/a_stream_grammar_with_positions_reads_bytes_that_are_not_utf8.stderr tests/compiler/tests/a_stream_grammar_with_positions_reads_bytes_that_are_not_utf8.stdin
Commit: a `@stream` grammar over an `io::Stream` that uses `here` or `span(p)` reads bytes too: `here` is a u32 offset, `span(p)` a byte span
Body: check_core_pilot.nika check_core_grammar_call: `stream_bytes` no longer requires `grammar_position_of(..) == ""` (ADR-text-positions-v3 D7: over bytes positions stay u32 unless `@text`; supervisor comment on #3485), so such an entry walks `GOverBytes` and only a text-making rule checks UTF-8 (ADR-grammar-input-v1 D2). The issue's probe (`b:bytes(until("\n")) p:here "\n"` over stdin with 0xff 0xfe in line 2) printed `Error: invalid UTF-8 at byte 21: 0xff` on HEAD's binary, now three `line of N bytes` rows; it also needed the first commit (`here` in a lexical rule skipped the `\n`, failing on valid text too). A grammar with `here` entered with both a String and a stream is now NK1187, as D7 says.
Fixes: #3485
Pushed: local 511001ab26370a0f41b77398d0cfd5d50924d2dc
Tests: new a_stream_grammar_with_positions_reads_bytes_that_are_not_utf8 (both settings) failed on $NIKAIA_OLD (NK1201: `s.end` is text::Pos), green now; new grammar_here_in_a_lexical_rule_consumes_nothing failed on $NIKAIA_OLD (printed `refused`), green; filters grammar_here, a_stream_grammar, grammar_span, stream (62) green both settings; lower-std fixpoint stable; pre-push expectations red on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it, red on $NIKAIA_OLD (cda009c84) too, no grammar in them; grammar filter (144) and here filter (64) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Grammars: a `@stream` entry over an `io::Stream` reads bytes also in a grammar that uses `here` or `span(p)`, where `here` is a `u32` byte offset and `span(p)` a `text::Span` (ADR-text-positions-v3 D7); mark the grammar `@text` for text positions.
Issue: broke I7: the Found said `here` over a stream waited for a decision and traced only the stream_bytes gate; the probe also failed for a second cause (the lower-case `__nikaia_here` template rule skipped whitespace, so `until("\n") p:here "\n"` failed even over a String), found only after the first fix
Owner: none
Comment: none
Friction: none
Disk freed: none; cache 2.9G, disk 30G free, new cache entry rust-library-user/82957004 973 MB
Reviewed: 5841f9720fc6945b81ec238d21a0854f82c9b36c891cf7539bf01c8e4ec7f85e
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
