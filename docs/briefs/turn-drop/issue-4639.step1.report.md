Result: done
Files: crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_facts.rs crates/nikaia/src/ledger_columns.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/ledger_columns.rs tests/compiler/tests/known/a_parallel_walk_may_build_trees_in_a_main_that_throws.nika tests/compiler/tests/known/a_parallel_walk_may_build_trees_in_a_main_that_throws.stdout tests/compiler/tests/a_parallel_walk_may_build_trees_in_a_main_that_throws.nika tests/compiler/tests/a_parallel_walk_may_build_trees_in_a_main_that_throws.stdout tests/compiler/tests/a_parallel_walk_that_builds_adds_its_budget_to_the_throw_set.nika tests/compiler/tests/a_parallel_walk_that_builds_adds_its_budget_to_the_throw_set.stdout
Commit: ledger: a par_iter element's task::OverBudget is in the throw set of the function that hands it on
Body: The ledger's throw set (throws_infer) counted task::OverBudget for `async e` and never for a par_iter lambda, so a function whose set held another error got a channel the walk's `?` could not enter, for a list as for a tree. The checker now names the lambdas whose element runs with a budget (budgeted_lambdas), and the throw set asks places_of_task of each once the ledger says which functions place, the question the emission is decided by.
Fixes: #4639
Changelog: A function that hands on the failures of a `par_iter` walk whose elements build lists or trees fails with `task::OverBudget` beside its other errors (ADR-async-v7 D28, ADR-327 D13); it was an internal compiler error (NK1343).
Gate: green
Reviewed: a1aaabe318f6815124d0b32ce0f862adb36fd42a76a8b7ee51a4710ac30aff13
Pushed: local 0c564a47d7fcb1a13ad625cd2f4e783927f052de
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgw7tLqSj3m1jytJAh
