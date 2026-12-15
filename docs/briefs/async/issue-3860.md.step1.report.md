Result: done
Files: crates/nikaia-compiler/src/type_rules.nika crates/nikaia-compiler/src/lowered/type_rules.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_rule_is_checked_before_the_value_a_method_ends_with.nika tests/compiler/tests/a_rule_is_checked_before_the_value_a_method_ends_with.stderr
Commit: type rules: a method that changes self keeps the rule before the value its body ends with
Part: #3860
Changelog: A type's rule is checked before the value a method that changes `self` ends with, as before a `return` (ADR-369 D2): it printed a broken value before.
Reviewed: c0b47c9004f01073242e3600eb28fba2336933338bf67ffd98fa75f20c1a66a1
Pushed: local 2994503565f25ef0da0e6015f4ee5fec77df14cc
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDv58s4ABZjDMtxcbrQ
