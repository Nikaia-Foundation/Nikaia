Result: done
Files: crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/views.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/views.nika crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_result_changed_before_it_is_returned_ties_its_views.nika tests/compiler/tests/a_result_changed_before_it_is_returned_ties_its_views.stdout
Commit: A result handed on `mut` before it is returned holds in each view what any of them held
Body: A struct with several views that a function builds from its parameters, hands to a `mut` parameter or a method that changes it, and returns was said to hold one parameter per view (`returns = "a: from x, b: from y"`), though the callee may swap the two; rustc refused the function (NK1343). Each of its views now comes from any of them, so the contract is true and the lowering writes one lifetime.
Part: #5035
Gate: green
Reviewed: 2545cbcf7a5bb1f3fffe86dc644494b7153e602d5051e04352dc5ed9ce16d1b6
Pushed: local 8a5a959d05d49fdea74eb3fcda63e2ef871c76f1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwjcuwyqY9HL6hq1Uj
