1. **Time and turns:** little went to the cause. The one `--test it` rebuild and rerun was the main wait, and a few turns went on my deleting `examples/http` in `target/check-tree`, where it is tracked, and then restoring it.
2. **Lookups:** only file locations: the test in `crates/nikaia/tests/it/examples.rs`, and `git log` on `examples/http` to find the move to `packages/http`.
3. **Checks:** I ran the one failing test, which was enough. I ran no fmt, clippy or pre-push, since nothing changed. The `ps` count told me nothing.
4. **Brief or builder.md change:** the QA input should list `git status --ignored --short` for any directory a failing test names, which would show the leftover at once.
5. **What the brief lacked:**
   - `knowledge: Core | A test that reads the file system can fail on git-ignored leftovers in a lane checkout while CI is green.`
6. **Traps:**
   - `Fact: Core | A moved or removed example or package leaves its ignored target/ behind, and examples::no_example_is_neither_run_nor_declared then fails; check with git status --ignored before reading commits.`
   - `Fact: Core | Worktrees under target/ (check-tree, ledger-tree) sit at other commits, so run git -C TREE ls-files PATH before deleting anything there.`
7. `Fact: none`
