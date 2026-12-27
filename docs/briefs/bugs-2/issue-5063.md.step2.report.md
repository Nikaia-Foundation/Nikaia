Result: done
Files: crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_core_flow.nika crates/nikaia-compiler/src/emit_core_leaves.nika crates/nikaia-compiler/src/emit_core_match.nika crates/nikaia-compiler/src/emit_core_reads.nika crates/nikaia-compiler/src/emit_expr.nika crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_places.rs crates/nikaia-compiler/src/lowered/check_values.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_core_flow.rs crates/nikaia-compiler/src/lowered/emit_core_leaves.rs crates/nikaia-compiler/src/lowered/emit_core_match.rs crates/nikaia-compiler/src/lowered/emit_core_reads.rs crates/nikaia-compiler/src/lowered/emit_expr.rs crates/nikaia-compiler/src/lowered/emit_stmt.rs crates/nikaia-compiler/src/lowered/rebuilds.rs tests/compiler/tests/known/a_struct_literal_at_the_head_of_a_match_is_bracketed.nika tests/compiler/tests/known/a_struct_literal_at_the_head_of_a_match_is_bracketed.stdout tests/compiler/tests/a_struct_literal_at_the_head_of_a_match_is_bracketed.nika tests/compiler/tests/a_struct_literal_at_the_head_of_a_match_is_bracketed.stdout 
Commit: emit: a struct literal read from, compared or walked is in brackets, so it may stand at the head of a match, if, while or for
Fixes: #5063
Changelog: none
Reviewed: ca5bbd19023288cc4ab3f697060bef5675ce0593edd9f3840bf07e3cf013cc4e
Pushed: local 0d1868422a0eaa4b23a76c15a53a5cddb0ba59e7
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
