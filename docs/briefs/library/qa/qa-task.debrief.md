1. **Most cost:** little. The run was a few calls, mostly reading `qa-input.txt`, finding that `examples/http/` held only an ignored `target/`, and rerunning the one test.
2. **Lookups:** the test's source (`crates/nikaia/tests/it/examples.rs`) and `git log` for `examples/http`, which showed d44c055d51 (#4656) had moved it.
3. **Checks:** only `cargo test ... --test it -- examples::no_example`, which passed; none wasted. I did not run it before the removal, since the suite log already showed it failing. I did not rerun the other short checks.
4. **One change:** `qa-task.md` could say to check for untracked or ignored leftovers (`git status --ignored <path>`) first when a red test walks the file system.
5. **Issue:** complete.
6. Fact: Core | A red test that walks directories (`examples::no_example_is_neither_run_nor_declared`) can come from an ignored `target/` left behind after a directory move such as `examples/http` to `packages/http` (d44c055d51); `git ls-files <dir>` printing nothing shows it.
7. Fact: none
