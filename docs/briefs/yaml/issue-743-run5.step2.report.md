Result: partial
Files: crates/nikaia-std/src/compiler/check_core_pilot.nika crates/nikaia-std/src/compiler/check_facts.nika crates/nikaia-std/src/compiler/check_grammar.nika crates/nikaia-std/src/compiler/check_program.nika crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_pilot.rs crates/nikaia-std/src/compiler/lowered/check_facts.rs crates/nikaia-std/src/compiler/lowered/check_grammar.rs crates/nikaia-std/src/compiler/lowered/check_program.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/grammar.rs docs/specification/20-nikaia-advance.md docs/specification/30-nikaia-tooling.md tests/compiler/tests/grammar_span_over_text_is_refused.nika tests/compiler/tests/grammar_span_over_text_is_refused.stderr tests/compiler/tests/grammar_here_and_span_over_text_are_positions.nika tests/compiler/tests/grammar_here_and_span_over_text_are_positions.stdout tests/compiler/tests/grammar_here_over_text_and_bytes_is_refused.nika tests/compiler/tests/grammar_here_over_text_and_bytes_is_refused.stderr
Commit: A grammar over text hands out positions of its input: here is a text::Pos, span(p) a text::Match (ADR-374 D7)
Changelog: Over text a grammar's `here` is a `text::Pos` and `span(p)` a `text::Match` of the input (ADR-374 D7), so a caller cuts what it handed over with `before`/`after`/`between` and an action reads `m.text()`; over a `Bytes` they stay a `u32` and a `text::Span`. A grammar that writes either and is entered with both kinds is refused with `NK1187`. Grammars are checked after the bodies that enter them, so their input kind is known.
Part: #743
Reviewed: d5a8e76242343430998bace29df7228a816949779e95b2dbff5aead0b6f4d5bf
Pushed: local 5789ca2a04702a85d4bc8da1860f51b06d029419
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
