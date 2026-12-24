Result: partial
Files: crates/nikaia-compiler/src/check_core_pilot.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_pilot.rs tests/compiler/tests/a_grammar_entry_called_without_throws_is_refused.nika tests/compiler/tests/a_grammar_entry_called_without_throws_is_refused.stderr
Commit: checker: a grammar entry called outside throws or catch is NK2605, not a rustc error
Part: #1216
Gate: green
Changelog: A call of a grammar's entry in a function that neither says `throws` nor handles it is refused with `NK2605`; it reached rustc before.
Reviewed: 8509e74d1a22e20e9eb5616b702d8f4a5c59a0034bd013d5ba54447a47171eec
Pushed: local 184ef5241d0994ea0a7cb2769887a179c2f54091
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
