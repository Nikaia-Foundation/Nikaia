Result: partial
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_field_that_holds_no_view_is_no_view_of_what_built_it.nika tests/compiler/tests/a_field_that_holds_no_view_is_no_view_of_what_built_it.stdout
Commit: views: a struct field whose type holds no view adds no reach, so NK2302 no longer blames what built it (ADR-views-v5 D5)
Part: #4262
Changelog: none
Reviewed: 5234a787cac3942f8593bf931198584cbaa51618e44bf3b90a6861a68ac6207f
Pushed: local bc1ede6b5a2fd10cc265cf07661136c5dfcf611a
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhd3qrQTQ4BjEHXdR5z
