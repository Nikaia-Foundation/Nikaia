Result: done
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered.rs tests/compiler/tests/a_runs_iter_hands_views_of_its_pairs_to_a_closure.nika tests/compiler/tests/a_runs_iter_hands_views_of_its_pairs_to_a_closure.stdout
Commit: A run's iter hands views of any element to a closure as a list's does
Changelog: `xs.iter().position(fn(p) { p.0 == "root" })` (and `any`, `all`, ...) over a `ref Array[(String, i64)]` no longer stops at NK1245: `Array::iter`'s item, unbound on a run of any element, is the run's element, lent as a `ref Vec`'s is (ADR-231 D1).
Part: #4183
Reviewed: 5f7e5820989bf319d40f13a2fbca49af09785da07a6a07e791939f9d6d9a7e16
Pushed: local 334233532a3f23c7e7c78f013599062b294b7d20
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
