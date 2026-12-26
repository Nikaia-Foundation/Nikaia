**(1) Cost:** almost nothing; about six tool calls. Most of it was reading the input and `examples.rs` to see that no commit was at fault.

**(2) Lookups:** only that `examples/http` had moved to `packages/http` (d44c055d51). `git status --ignored examples/` shows the leftover at once.

**(3) Checks:** I ran the one failing test, which passed; none were wasted. I skipped clippy, fmt and pre-push because no file changed.

**(4) Change:** have `qa-task.md` say that for a "checks nothing" or other on-disk walk failure, first run `git status --ignored` on the named directory. Better still, the driver could remove directories that hold only ignored `target/` output before the short checks.

**(5) Missing from the input:**
- `knowledge: Core | A directory moved or removed on develop stays in a checkout as ignored build output, and tests that walk the disk still see it.`

**(6)**
Fact: Core | If `no_example_is_neither_run_nor_declared` names a directory with no tracked files (`git ls-files examples/NAME` is empty), it is a leftover `target/`: check that nothing else is in it and delete it.

**(7)**
Fact: none
