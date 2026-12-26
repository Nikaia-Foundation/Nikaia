1. **Time:** almost nothing. The run took a few turns, and the one real wait was building the `it` test target to run a single test.
2. **Lookups:** `examples.rs` (what "checks nothing" means) and `git status --ignored`, which showed `examples/http/` held only an ignored `target/`. The brief could not have known this.
3. **Checks:** I ran `examples::no_example_is_neither_run_nor_declared` after the removal, and none was wasted. I ran no build, fmt, clippy or pre-push step on its own, as nothing changed in tracked files.
4. **Brief change:** in the QA template, say that a failure naming a path should first be checked with `git status --ignored PATH`, since it may be a leftover in the checkout and no commit's fault.
5. **Issue:** `complete`. The input file held the failing test, its message and the unpushed commits.
6. Fact: Core | A tracked folder that is moved or deleted leaves its ignored `target/` in every checkout that built it, and `examples::no_example_is_neither_run_nor_declared` then fails until that leftover is removed (`examples/http/` after d44c055d51, 2026-12-26).
7. Fact: none
