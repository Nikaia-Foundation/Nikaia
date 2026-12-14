Result: done
Files: crates/nikaia-std/src/compiler/check_grammar.nika crates/nikaia-std/src/compiler/emit_grammar.nika crates/nikaia-std/src/compiler/emit_pattern.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_grammar.rs crates/nikaia-std/src/compiler/lowered/emit_grammar.rs crates/nikaia-std/src/compiler/lowered/emit_pattern.rs crates/nikaia-std/src/grammar.rs docs/specification/20-nikaia-advance.md tests/compiler/tests/grammar_bytes_binds_the_names_inside.nika tests/compiler/tests/grammar_bytes_binds_the_names_inside.stdout
Commit: A grammar's bytes(p) binds the names inside p, as text(p) does
Part: #2409
Changelog: A grammar's `bytes(p)` now binds the names inside `p` for the action and a guard, as `text(p)` does; the bound bytes are read unchecked (Part II 10, the `x:p` row).
Reviewed: d609cc8ef4137b9f8d30cf79b1eec91d7eda0c1e745bafc72cea0debd16ad012
Pushed: local 5b2cd7cdfa987be2d4dc51a398d50c53056ccb2a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
