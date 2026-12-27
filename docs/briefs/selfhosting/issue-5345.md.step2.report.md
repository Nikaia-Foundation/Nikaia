Result: partial
Files: crates/nikaia-compiler/src/check_references.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_references.rs tests/compiler/tests/an_optional_part_proved_in_an_arm_is_lent_to_a_mut_parameter.nika tests/compiler/tests/an_optional_part_proved_in_an_arm_is_lent_to_a_mut_parameter.stdout
Commit: check: an optional part an arm binds in place is lent to a `mut` parameter once proved
Body: In an arm of a `match` over a subject that may change, `if other != null { add(other, 2) }` drew NK1102 for a named function and NK1343 for a function value. The proved read of a part bound in place is typed as a view; it is now lent `mut` out of its option (ADR-views-v5 D3, ADR-382 D5). The other hunks of check_references.nika are only `nikaia fmt`, which the committed file had drifted from.
Part: #5345
Tests: an_optional_part_proved_in_an_arm_is_lent_to_a_mut_parameter green at both settings, fails on the unfixed compiler
Gate: green
Changelog: An optional part bound in a `match` arm can be handed to a `mut` parameter once `!= null` is proved; it was refused as a view (NK1102) or ended in an internal error.
Reviewed: 369e611455d8e1e3dd3247b3977543a4c20f30237e6305b87ba077ba54d7947b
Pushed: local 1a3696b2f6fe1550dc278b93569d6f4a2feede8e
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtgiwyAuS2FF64javP
