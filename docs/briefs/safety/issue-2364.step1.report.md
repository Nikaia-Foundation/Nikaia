Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/a_branch_value_is_outside_by_its_branch.nika tests/compiler/tests/a_branch_value_is_outside_by_its_branch.stdout tests/compiler/tests/a_branch_value_is_outside_by_its_branch.stderr
Commit: An if, a match or a block is outside by the value it ends in, not by its condition
Body: from_outside and outside_source judged an if by its condition and a match by its scrutinee and guards, so `if process::run(...).ok { name } else { "" }` was outside and D10's literal match was right only by accident, while a block's tail was not followed at all. They now take the branch tails, the arm bodies and a block's tail (ADR-raw-sinks-1 D10). Part of #2364.
Part: #2364
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Reviewed: 164f34770ba39e52d693ec29051f042b1b3eb470e07929cb452e9d920a6ead95
Pushed: local 8a33eac818e625dd1e73f1668335472eabb141dc
