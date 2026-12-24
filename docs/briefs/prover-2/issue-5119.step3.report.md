Result: done
Files: crates/nikaia-compiler/src/emit_core_places.nika crates/nikaia-compiler/src/lowered/emit_core_places.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_with_puts_a_plain_value_into_a_boxed_nullable_field.nika tests/compiler/tests/a_with_puts_a_plain_value_into_a_boxed_nullable_field.stdout
Commit: A `with` puts a plain value into a boxed nullable field
Part: #5119
Tests: green
Gate: green
Changelog: A `with` gives a nullable field of a recursive type a plain value | `t with { c: C { .. } }`, where `c: C?` is held in a box because the type is recursive, is built as the literal builds it; rustc no longer refuses it (NK1343).
Reviewed: aaff0b24376b1e44b9e209b324f0cddf400307d57e7e293ac0ea2c936a76a144
Pushed: local fb2dec76cbabd543e3afe8c3191f71eecd0ef639
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
