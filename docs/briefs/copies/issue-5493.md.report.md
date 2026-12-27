Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_fold.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_fold.rs tests/compiler/tests/a_method_is_named_like_a_word_rust_reserves.nika tests/compiler/tests/a_method_is_named_like_a_word_rust_reserves.stdout tests/compiler/tests/known/a_method_is_named_like_a_word_rust_reserves.nika tests/compiler/tests/known/a_method_is_named_like_a_word_rust_reserves.stdout
Commit: A method may be named like a word Rust reserves
Body: Every direct call `x.gen()` failed, not only one in a text: the definition was written `r#gen`, but the general method call (`emit_core_method_call_body` in emit_core_calls.nika) wrote the name bare, and so did a grammar fold's merge (`Count::final`, `emit_fold_merge` in emit_fold.nika). Both now go through `escaped_name` (ADR-298 D9).
Fixes: #5493
Tests: a_method_is_named_like_a_word_rust_reserves failed with NK1343 on the unfixed compiler (committed as a known defect first) and was moved into tests/ by `nikaia test --known`; green in both settings, with the tests matching rust_reserves, reserved_word, rust_keyword, par_fold and span_and_text_end; clippy green; pre-push green (expectations 1334 tests)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method may be named like a word Rust reserves and Nikaia does not (`gen`, `try`, `move`, `loop`): a call of one was an internal compiler error (NK1343), and so was one named as a grammar fold's merge.
Issue: complete
Friction: none
Disk freed: none
Reviewed: 03d433c7c0764192f0405fa4349ef9f7993e1dd95957dd746a66c23e49e5be26
Pushed: local 776d9647317895fa147b9a1f4c969e51d415afe8
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDszPZR54iygcv7nMH6
