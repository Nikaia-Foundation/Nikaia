1. **Cost:** little. The log named the failing test and directory, so the only work was seeing that `examples/http/` held just an ignored `target/`.
2. **Looked up:** `git log -- examples/http` (moved by d44c055d51) and the test body in `crates/nikaia/tests/it/examples.rs`. The brief could not have known either.
3. **Checks:** the failing test alone, `cargo fmt --all`, clippy and pre-push. I ran clippy twice because my first filter cut its output before the result; the second run was cached (0.11 s). I did not watch the test fail in my own run before the fix; the failure is from the driver's log.
4. **One change:** `qa-task.md` could say to check first whether a red test depends on untracked or ignored files in the lane's long-lived checkout (`git status --ignored <path>`).
5. **Issue:** complete.
6. Fact: Core | A test that walks directories can be red only in a long-lived checkout, because a moved or removed package leaves its ignored `target/` behind (examples/http after d44c055d51, 2026-12-26).
7. Fact: none
