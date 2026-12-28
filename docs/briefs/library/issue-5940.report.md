Result: done
Tests: 231 tests of tests/compiler with the filters grammar and fold green at both settings, clippy green, pre-push's expectations green (1409); of the Rust `it` binary 1814 passed and none failed before it was stopped
Gate: green
Deviation: the run hit the time limit while it ran the whole `it` binary; the supervisor stopped that and committed
Found: none
Needs: none
Changelog: A `fold` or `par_fold` in a grammar may name a rule that takes a type, `fold(Item[T], ..)`.
Issue: complete
Pushed: local 4f9eeee34d8e6d29b3f9e1c26ae87cd679983ba2
Commit: A fold over a rule that takes a type folds that type's copy of the rule (Fixes #5940)
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
