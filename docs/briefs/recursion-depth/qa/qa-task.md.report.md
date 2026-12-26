Result: done
Files: none
Commit: none
Body: no commit broke the step; `examples::no_example_is_neither_run_nor_declared` failed on an untracked, git-ignored examples/http/target/ left in the lane's checkout since d44c055d51 moved the example to packages/http; the directory is deleted.
Fixes: none
Pushed: none
Tests: cargo test --profile fast -p nikaia --test it -- examples::no_example: 1 passed after the deletion (red run in suite.log: 2815 passed, this 1 failed)
Gate: green
Deviation: also deleted examples/http in target/check-tree, where it was tracked (older commit), then restored it with `git restore`; that tree's status is clean.
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: a moved or removed example leaves its ignored target/ behind in every checkout that built it, and `no_example_is_neither_run_nor_declared` (crates/nikaia/tests/it/examples.rs) then fails there though CI is green; `mkdir -p examples/x/target` reproduces it (other lanes' checkouts may hold examples/http/target too).
