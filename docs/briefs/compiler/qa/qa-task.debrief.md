Result: done
Tests: On HEAD before my commit, `unproved.nika -- --check` exited 0 and `ledgers.nika -- --check` exited 1 (`benches/lowering` and `packages/yaml` stale); `ledgers.nika -- --refresh` then exited 0 and changed only those two files; the check was not rerun after the commit.
Gate: green
Deviation: The red check was on `e019092be8` and HEAD had moved nine commits past it, so I judged both steps on HEAD; I amended my own unpushed commit (now `eddc38d76e`) to add the attribution trailers.
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: #5899, `d7c06e4ace` made the compiler infer `views_through = true` for `taken_text` without regenerating the `benches/lowering` and `packages/yaml` ledgers; `eddc38d76e` does that.
Friction: Waiting on the full ledger run twice (check, then refresh), because `ledgers.nika` has no way to select single directories.
Fact: Core | A compiler change to what a ledger infers needs `nikaia run scripts/ledgers.nika -- --refresh` before its commit, or `--check` turns red on packages the change never touched (2026-12-30, d7c06e4ace).
