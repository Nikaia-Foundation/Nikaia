Result: partial
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_narrow.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_narrow.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/keep.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_proved_optional_text_parameter_compared_with_text.nika tests/compiler/tests/a_proved_optional_text_parameter_compared_with_text.stdout tests/compiler/tests/an_optional_read_behind_null_is_handed_to_a_text_parameter.nika tests/compiler/tests/an_optional_read_behind_null_is_handed_to_a_text_parameter.stdout 
Commit: A text read behind `?? null` and a proved optional text compared with text compile
Body: Two shapes the checker accepted and the lowering refused with NK1343, met while moving trust.rs. A list's or map's text read behind `?? null` handed to a `String?` parameter is lent as the read is, and a `String?` parameter or view proved not null is compared through its narrowed read.
Part: #4183
Changelog: a list's or map's read behind `?? null` handed to a `String?` parameter, and a `String?` parameter or view proved not null and compared with text (`x != null && x == "a"`), compile instead of drawing NK1343
Reviewed: 2339ad27b0174141609197c435da231be8b3685e5620084ed25d5859e920fc41
Pushed: local 0507ccbd93a7634ff6ce7e31590335c20a8e3e46
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
