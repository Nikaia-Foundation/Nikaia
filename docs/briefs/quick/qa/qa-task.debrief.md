**(1) Cost:** little. It was one red test with a plain log, and most of the turns went on the report and commit mechanics. The `ls` of `docs/briefs/quick/` printed several hundred useless names.

**(2) Looked up:** the guard's rule in `crates/nikaia/tests/it/range_spelling.rs` (a `for` head with `..` and no `..<`). The failing line was already in the input.

**(3) Checks:** `range_spelling::`, the one program with `--both-settings`, `fmt` and pre-push were all useful. The `cargo build` was a 0.09 s no-op, so it cost nothing.

**(4) One change:** builder.md's cheap checks should run `range_spelling::` whenever a `.nika` file is added or changed. The builder of 6eccf5b263 would then have caught this before committing.

**(5) Issue:** complete.

**(6)** Fact: Core | A `for` head written `a..b` in any `.nika` of the tree fails `range_spelling::no_nika_source_in_the_tree_was_left_on_the_old_meaning`, so write `a..<b`, or end the line with `// the end included`, and run `cargo test --profile fast -p nikaia --test it -- range_spelling::` for a new test program (6eccf5b263, fixed in cd1a4344, 2026-12-26).

**(7)** Fact: none
