Result: partial
Files: crates/nikaia-compiler/src/buffers.nika crates/nikaia-compiler/src/keep.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/lowered/buffers.rs crates/nikaia-compiler/src/lowered/keep.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs tests/compiler/tests/a_view_an_arm_hands_back_from_its_own_local_is_kept_by_the_caller.nika tests/compiler/tests/a_view_an_arm_hands_back_from_its_own_local_is_kept_by_the_caller.stdout tests/compiler/tests/a_keeping_method_is_known_by_its_receivers_type.nika tests/compiler/tests/a_keeping_method_is_known_by_its_receivers_type.stdout packages/logic/src/sv_check.nika crates/nikaia-compiler/src/lowered/logic/lowered/sv_check.rs crates/nikaia-compiler/src/lowered/logic/lowered.rs crates/nikaia-compiler/src/lowered.rs
Commit: logic: the st checker's 14 rules as pure sv_rule_<kind>; keeps: an arm's tail hands back its locals' keep, a keeping method is known by its receiver's type
Part: #4262
Changelog: none
Reviewed: cfd3a89cbfab6232696de13c237b970e0dc387d377edb0562292dcb9212c1f70
Pushed: local c99f881dc9cb6b17fb52ef39d20b846ca60f8534
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhd3qrQTQ4BjEHXdR5z
