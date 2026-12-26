**(1) Time:** very little. The one cargo test build and run was the slowest step; finding the cause took about four short calls.

**(2) Lookups:** why `examples/http/` existed (moved to `packages/http` by d44c055d51, #4656) and whether the short checks run in the main checkout or `target/check-tree`.

**(3) Checks:** I ran only the failing test, and none were wasted. I did not run `pre-push`, clippy or the rest of the suite, since no tracked file changed.

**(4) One change:** have `qa-input.txt` name the directory the red checks ran in. A test failing on an untracked leftover would then be quicker to place.

**(5) Issue** (here, the QA input): `knowledge: Core | A test that walks the working tree (such as no_example_is_neither_run_nor_declared) also sees git-ignored leftovers, so check git ls-files on the path it names before blaming a commit.`

**(6)**
Fact: Core | When a package moves or is deleted, its ignored `examples/NAME/target/` stays in older checkouts and turns `examples::no_example_is_neither_run_nor_declared` red on no commit; delete the leftover (2026-12-26, d44c055d51).

**(7)**
Fact: none
