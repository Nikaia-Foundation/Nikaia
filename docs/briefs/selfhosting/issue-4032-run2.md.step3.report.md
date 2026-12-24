Result: done
Files: crates/nikaia-compiler/src/emit_pattern.nika crates/nikaia-compiler/src/lowered/emit_pattern.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/grammar_span_ends_in_fail.nika tests/compiler/tests/grammar_span_ends_in_fail.stdout
Commit: grammar: a span(..) that binds names may end in fail("…")
Body: `at:span(name:NAME "=" fail("…"))` was accepted and stopped in rustc (NK1343): the lowering put the range's end on the `fail`, which has no value the engine can type. An `empty` after it, never reached, carries the end now.
Part: #4032
Tests: grammar_span_ends_in_fail (NK1343 on the compiler before the fix)
Gate: green
Changelog: Fixed: in a grammar, a labelled `span(..)` that binds names and ends in `fail("…")` no longer stops with NK1343.
Reviewed: d8ccf82fb88f26c3bd8683f8900ff07c9b63957617553971c40b6e5de9fa9229
Pushed: local 662ae6d6e145d5a162ed9a636e7ef69282d496de
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
