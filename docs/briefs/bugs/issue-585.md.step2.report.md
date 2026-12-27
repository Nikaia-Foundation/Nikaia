Result: done
Files: crates/nikaia-compiler/src/views.nika crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia/tests/it/result_source.rs tests/compiler/tests/views_trait_result_without_from_owns_its_value.stderr tests/compiler/tests/views_result_source_accepted.nika tests/compiler/tests/views_result_source_accepted.stdout tests/compiler/tests/views_result_source_dangle.nika tests/compiler/tests/views_result_source_dangle.stderr tests/compiler/tests/views_trait_impl_result_marks_each_parameter.nika tests/compiler/tests/views_trait_impl_result_marks_each_parameter.stderr
Commit: D26 marks each parameter it names and holds an impl's written from against the trait's; result_source cases become test programs
Body: An impl method whose result is a view of a parameter the trait does not name now draws NK2302 with the caret on that parameter and a label on each parameter the trait names, instead of one caret on the declaration; an impl that writes its own `from` (narrower or owned trait) is checked against the trait's too (ADR-views-v5 D26). The accepted and dangle cases of crates/nikaia/tests/it/result_source.rs move to tests/compiler/tests programs (32 Rust tests removed; those that need the Rust API stay).
Fixes: #585
Changelog: Fixed: NK2302 for a trait impl's result marks each parameter it names, and an impl's written `from` is held against the trait's (#585).
Reviewed: 630ca47cfc488223c23d914db38898f0101e97e85a1f7ac36cd4701551375d72
Pushed: local 1f9eaffecde872a6554ac4d846b7811758ff5064
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
