Result: done
Files: crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered/prover_walk.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_mut_whole_number_parameter_is_a_prover_name.nika tests/compiler/tests/a_mut_whole_number_parameter_is_a_prover_name.stdout tests/compiler/tests/a_mut_whole_number_parameter_a_call_may_change_is_not_followed.nika tests/compiler/tests/a_mut_whole_number_parameter_a_call_may_change_is_not_followed.stderr
Commit: prover: a mut whole-number parameter is followed as a let mut is
Body: `fn k(mut x: i64) { if x > 0 { assert(x > 0) } }` drew NK1300 "`x` is not a whole number the prover reads": prover_function named only non-`mut` whole-number parameters (traced, prover_walk.nika). A `mut` one is now an int, loose and a mutable with its entry value, followed as a `let mut` (ADR-prover-walk-v1 D3, D15) unless `untracked_in`/`pinned_in` of the body name it (a call or a lambda may change it); it is no precondition name. The `mut self` half of the Found already proved on HEAD (#3425's `stays` filter).
Fixes: #3427
Changelog: none
Reviewed: 4339cb779143f5cb8a9dc9032f300d92c4c0976dbf34a2989aa4b479a4e39651
Pushed: local 986ad86ee91073eaa3b280319a70f3abff6035c4
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
