1. **Time:** the whole run was short. The most went into the one 10-minute-timeout call (build, test program, `it` filter, fmt) and into reading the range test to learn why `0..3` was refused.
2. **Looked up:** the `range_spelling` rule, that a `for` head with `..` needs `..<` or `// the end included`, and whether the program's `.stdout` relied on the inclusive end (it did: 0+1+2+3).
3. **Checks:** the changed program with `--both-settings`, `it range_spelling::`, `fmt --check`, `pre-push` and the commit dry run all applied. The `cargo build` did no work (0.08 s), but it was needed to rule out a stale binary. Clippy was rightly skipped, as no Rust changed.
4. **Biggest saving:** have builders that add or edit a `.nika` program run `it range_spelling::` before committing, which would have avoided this QA run.
5. **Issue:** complete.
6. Fact: Core | A `for` head in any `.nika` file, test programs included, writes `..<` or ends in `// the end included`; `cargo test --profile fast -p nikaia --test it -- range_spelling::` checks it, and `pre-push.nika` does not.
7. Fact: none
