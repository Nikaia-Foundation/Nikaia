Result: done
Files: crates/nikaia-std/src/compiler/check_core_pilot.nika crates/nikaia-std/src/compiler/check_grammar.nika crates/nikaia-std/src/compiler/project_check.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_core_pilot.rs crates/nikaia-std/src/compiler/lowered/check_grammar.rs crates/nikaia-std/src/compiler/lowered/project_check.rs crates/nikaia-std/src/compiler/nikaia.proofs docs/specification/30-nikaia-tooling.md tests/compiler/tests/a_label_viewing_the_input_handed_to_a_stream_entrys_repeated_rule_over_a_stream_is_refused.nika tests/compiler/tests/a_label_viewing_the_input_handed_to_a_stream_entrys_repeated_rule_over_a_stream_is_refused.stderr
Commit: A label that views the input, handed to a @stream entry's repeated rule over a stream, is refused with NK2309
Body: check_grammar.nika `grammar_viewing_label` walks the entry's sequence: a label bound before a repeated call (`Run(d)*`, `Run(d){n}`) whose values read it, typed by `pattern_type`, views the input when its type is text or names a type `borrowing_types` finds (lists and nullables of them too); check_core_pilot asks it where a `@stream` entry is walked over an `io::Stream` or `net::Stream`, and refuses the walk with NK2309 naming label, repeated rule, entry and the way out (`.clone()` where its rule builds it, or an owned type). Over text in memory nothing is refused here (the engine still refuses it until #3688). project_check sums NK2309 in its own footer line; NK2309 added to the NK23xx row of 30-nikaia-tooling.md. Only grammars declared in the walking file are asked (a grammar of a file beside it is not). No new Rust.
Fixes: #3321
Pushed: local 191284b9c55cf4f66b7164beeebf3fb3f638571d
Tests: new a_label_viewing_the_input_handed_to_a_stream_entrys_repeated_rule_over_a_stream_is_refused (.stderr: NK2309 for a struct label and a Vec label, an i64 label passes) FAILED on $NIKAIA_OLD (engine's §3 message at build), passes now; `nikaia test --filter stream --filter grammar_emit` 61 passed; clippy, cargo fmt, pre-push (expectations 826 tests) green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A `@stream` entry walked over a stream refuses a label that views the input and is handed to its repeated rule with NK2309, in Nikaia's words instead of winnow-grammar's ADR 27 §3 message
Issue: complete
Owner: none
Comment: #3688 The block-reader half is built (NK2309, checker, #3321); the in-memory probe in tests/compiler/tests/known/a_label_viewing_in_memory_input_is_handed_to_a_stream_entrys_repeated_rule.nika still draws the engine's §3 message and waits for the winnow-grammar change.
Friction: none
Disk freed: none (cache 5.1G, disk 7.2G free; new entry over 100 MB: rust-library-user/a9ddb3d8 882 MB)
Reviewed: a16bf47b707d3a33cd603e33345aa2e8553c06870103fa19baa44c92b5e1678a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
