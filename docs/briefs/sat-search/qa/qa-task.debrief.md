1. **Most time:** waiting on two background runs, about 9 minutes of `lower-std` and build, then about 18 minutes of tests, clippy and pre-push. The turns went mostly on the `walk-version` red: reading the step and how the driver calls it.
2. **Looked up:** that the driver runs `walk-version` with `push --since origin/develop` (`scripts/drive.nika`), while a plain staged `pre-push` judges only the staged diff.
3. **Checks:** `unproved --check`, `range_spelling`, `agent_leftovers`, the prover tests, the fixpoint, pre-push and clippy. The first clippy run was wasted: `| head` filled up with manifest and macro warnings, so I reran it for the exit code.
4. **One change:** have builder.md give the clippy command as one that prints its exit status, not a filtered head.
5. **Missing from the brief:** `knowledge: Scripts | A QA fix to a walk file shows walk-version red on a staged pre-push run although the driver's --since origin/develop run is green when the unpushed range already raises WALK_VERSION.`
6. Traps:
   - `Fact: Scripts | A QA commit on a walk file is checked for walk-version with "nikaia run scripts/pre-push.nika -- push --since refs/remotes/origin/develop --only walk-version", not the staged run.`
   - `Fact: Core | Judge clippy by its exit status (redirect to a file, then echo $?), since "grep warning | head" fills with manifest and macro warnings and can hide an error.`
7. `Fact: none`
