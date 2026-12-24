1. **Cost:** waiting on long runs. Pre-push's `expectations` step ran 1108 tests (over 10 minutes), and the build and `lower-std` cycle came before it. The diagnosis itself took about three turns.
2. **Looked up:** which index was new. The suite log named only per-file counts, so I ran `check --unproved-checks=error` and picked the site out of the diff.
3. **Checks:** `unproved.nika --check`, the 7 `dsl` tests, fmt, clippy and pre-push. None failed after the fix. The full expectations run was forced by staging compiler sources and added little for a three-line guard. My `sleep 1` call was wasted.
4. **Change:** have `unproved.nika --check` print the `file:line` of each new site, not only the counts. I did not check how hard that is.
5. **Issue:** complete (the input named the red step, the file and the command).
6. Fact: Ledger and bounds proofs | When `unproved.nika --check` says `grew`, compare `--unproved-checks=error` sites against the unpushed diff: a per-file line over its ledger (here `project_check.nika overflow 35 (ledger 31)`) can be listed although only the total named on the `grew:` line is red.
   Fact: Core | A commit staging compiler `.nika` makes `pre-push.nika` run every expectation test, over 10 minutes, so start it with `run_in_background`.
7. Fact: Ledger and bounds proofs | `nikaia run scripts/unproved.nika -- --check` is the measure; compiler `src` was index 978, overflow 989, division 3 at 61e6ada1 (2026-12-24).
   Fact: Ledger and bounds proofs | Indexing `path[path.len() - 1]` on a `Vec` parameter is unproved until `if path.is_empty() { return null }` precedes it (61e6ada1, 2026-12-24).
