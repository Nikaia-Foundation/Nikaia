Result: done
Files: crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_method.rs tests/compiler/tests/a_runs_iter_hands_its_numbers_to_all_and_any.nika tests/compiler/tests/a_runs_iter_hands_its_numbers_to_all_and_any.stdout
Commit: A run's iter hands its numbers to all and any as a list's does
Part: #4256
Changelog: `xs.iter().all(f)` / `any(f)` over an `Array[i64]` parameter or a `ref Array[i64]` result no longer stops at NK1343: `Array::iter`'s item, unbound on a run, is the run's element, read out of the view (ADR-231 D1).
Reviewed: 9792579388a66371b74441f6bcc07040a17e4333ed1364f6b1c91eec2b708d36
Pushed: local 0bf90ece66618934647b29523079d61508f96610
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
