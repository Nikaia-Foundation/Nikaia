Result: partial
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_takes.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered/logic/lowered/sv_simplex.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_number_a_name_read_from_a_map_is_copied_past_a_jump.nika tests/compiler/tests/a_number_a_name_read_from_a_map_is_copied_past_a_jump.stdout
Commit: checker: a number read past a jump off a name bound to a map's read is copied out, as `m[k] ?? continue` is (#456)
Changelog: `let kind = m[k]` over a map of numbers or `bool`s, then `kind ?? continue` or `kind ?? return x`, is the number and not a view of the map: it compiles where rustc refused it (NK1343).
Part: #3784
Gate: green
Reviewed: fcd0f37273005b26cecd82e7fa09c0d3741276ec564ba13a7e38129c28a21d96
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
