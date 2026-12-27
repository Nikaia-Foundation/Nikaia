Result: done
Files: crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs tests/compiler/tests/a_match_on_a_mut_text_parameter_reads_its_text.nika tests/compiler/tests/a_match_on_a_mut_text_parameter_reads_its_text.stdout
Commit: A `match` on a `mut` text parameter reads the text behind its reference
Body: `match s { "a" => .. }` with `mut s: String` was NK1343 "mismatched types", in a lambda or not. Traced: `emit_match_subject` (emit_core_match.nika) wrote `&*s`, which reaches the `&str` from a text but only the text from a `&mut` to one. No Rust written by hand.
Changelog: A `match` on a `mut` text parameter against texts works; it was an internal compiler error.
Part: #5137
Reviewed: 34d40c6521053ae9d8f4168e3eb402fa675626c749cdc479978a2cc1435b393b
Pushed: local abca332de94ae2d5332b2fdf3e9969e8edadee97
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
